//! Synchronisation PC ↔ téléphone sur le réseau de la maison, sans aucun service extérieur.
//!
//! Le PC ouvre un petit serveur et affiche un QR code qui porte ses adresses et une clé tirée
//! au hasard. Tous les échanges sont chiffrés avec cette clé. Le PC ne décide de rien : il
//! envoie ses campagnes et range ce que le téléphone lui renvoie. Le téléphone compare les deux
//! côtés avec la dernière synchronisation et demande à l'utilisateur en cas de conflit.
//! Rien n'est jamais supprimé, et tout fichier remplacé est d'abord sauvegardé.

use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

const PREFIXE: &str = "GPF1";
const MODELES: &str = "modeles_personnels.json";
const ETAT: &str = "synchro.json";
/// Taille maximale d'un message (garde-fou).
const MAX: usize = 64 * 1024 * 1024;

/// Fichier échangé : une campagne ou les modèles personnels.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fichier {
    pub nom: String,
    pub contenu: String,
    /// Date de modification (secondes depuis 1970), pour aider à choisir.
    pub modifie: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ecriture {
    pub nom: String,
    pub contenu: String,
    /// Empreinte attendue avant remplacement : refus si le fichier a changé entre-temps.
    pub attendu: Option<String>,
}

#[derive(Serialize, Deserialize)]
enum Demande {
    Inventaire,
    Ecrire(Vec<Ecriture>),
}

#[derive(Serialize, Deserialize)]
enum Reponse {
    Inventaire(Vec<Fichier>),
    Ecrit(Vec<String>),
    Erreur(String),
}

pub fn empreinte(contenu: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(contenu.as_bytes())
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

// ------------------------------------------------------------------ fichiers

fn nom_valide(nom: &str) -> bool {
    nom == MODELES
        || (nom.ends_with(".json")
            && !nom.ends_with(".combat.json")
            && !nom.starts_with('.')
            && !nom.contains(['/', '\\', ':']))
}

/// Les modèles personnels sont rangés à côté du dossier des campagnes.
fn chemin_de(dossier: &Path, nom: &str) -> PathBuf {
    if nom == MODELES {
        dossier.parent().unwrap_or(dossier).join(MODELES)
    } else {
        dossier.join(nom)
    }
}

pub fn inventaire(dossier: &Path) -> Vec<Fichier> {
    let mut noms: Vec<String> = std::fs::read_dir(dossier)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n != MODELES && nom_valide(n))
        .collect();
    noms.push(MODELES.to_string());
    noms.sort();
    noms.into_iter()
        .filter_map(|nom| {
            let chemin = chemin_de(dossier, &nom);
            let contenu = std::fs::read_to_string(&chemin).ok()?;
            let modifie = std::fs::metadata(&chemin)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            Some(Fichier {
                nom,
                contenu,
                modifie,
            })
        })
        .collect()
}

/// Range les fichiers reçus. Tout est contrôlé avant la première écriture.
pub fn ecrire(dossier: &Path, ecritures: &[Ecriture]) -> Result<Vec<String>, String> {
    for e in ecritures {
        if !nom_valide(&e.nom) {
            return Err(format!("Nom de fichier refusé : {}", e.nom));
        }
        let actuel = std::fs::read_to_string(chemin_de(dossier, &e.nom))
            .ok()
            .map(|c| empreinte(&c));
        if actuel != e.attendu {
            return Err(format!(
                "« {} » a changé pendant la synchronisation : recommencez",
                e.nom
            ));
        }
        if e.nom != MODELES {
            campagne::fichier::depuis_json(&e.contenu).map_err(|err| {
                format!("« {} » illisible (versions différentes ?) : {err}", e.nom)
            })?;
        }
    }
    let secours = dossier.join("sauvegardes-synchro");
    let instant = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut ecrits = Vec::new();
    for e in ecritures {
        let chemin = chemin_de(dossier, &e.nom);
        let erreur = |x: std::io::Error| format!("Écriture de « {} » impossible : {x}", e.nom);
        if let Some(parent) = chemin.parent() {
            std::fs::create_dir_all(parent).map_err(erreur)?;
        }
        if chemin.exists() {
            std::fs::create_dir_all(&secours).map_err(erreur)?;
            std::fs::copy(&chemin, secours.join(format!("{instant}-{}", e.nom))).map_err(erreur)?;
        }
        let tmp = chemin.with_extension("synchro.tmp");
        std::fs::write(&tmp, &e.contenu).map_err(erreur)?;
        std::fs::rename(&tmp, &chemin).map_err(erreur)?;
        ecrits.push(e.nom.clone());
    }
    Ok(ecrits)
}

// ------------------------------------------------------------------ messages chiffrés

struct Canal {
    flux: TcpStream,
    chiffre: ChaCha20Poly1305,
    /// Numéro de connexion tiré par le PC : empêche de rejouer une ancienne conversation.
    session: [u8; 16],
}

impl Canal {
    fn envoyer<T: Serialize>(&mut self, sens: u8, message: &T) -> Result<(), String> {
        let clair = serde_json::to_vec(message).map_err(|e| e.to_string())?;
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let mut aad = self.session.to_vec();
        aad.push(sens);
        let chiffre = self
            .chiffre
            .encrypt(
                &nonce,
                Payload {
                    msg: &clair,
                    aad: &aad,
                },
            )
            .map_err(|_| "Chiffrement impossible".to_string())?;
        let taille = (nonce.len() + chiffre.len()) as u32;
        self.flux
            .write_all(&taille.to_be_bytes())
            .and_then(|()| self.flux.write_all(&nonce))
            .and_then(|()| self.flux.write_all(&chiffre))
            .map_err(|e| format!("Envoi interrompu : {e}"))
    }

    fn recevoir<T: for<'a> Deserialize<'a>>(&mut self, sens: u8) -> Result<T, String> {
        let coupe = |e: std::io::Error| format!("Liaison interrompue : {e}");
        let mut t = [0u8; 4];
        self.flux.read_exact(&mut t).map_err(coupe)?;
        let taille = u32::from_be_bytes(t) as usize;
        if !(12..=MAX).contains(&taille) {
            return Err("Message refusé".into());
        }
        let mut octets = Vec::new();
        (&mut self.flux)
            .take(taille as u64)
            .read_to_end(&mut octets)
            .map_err(coupe)?;
        if octets.len() != taille {
            return Err("Liaison interrompue".into());
        }
        let mut aad = self.session.to_vec();
        aad.push(sens);
        let clair = self
            .chiffre
            .decrypt(
                Nonce::from_slice(&octets[..12]),
                Payload {
                    msg: &octets[12..],
                    aad: &aad,
                },
            )
            .map_err(|_| "Code de synchronisation incorrect ou périmé".to_string())?;
        serde_json::from_slice(&clair).map_err(|e| format!("Message illisible : {e}"))
    }
}

fn regler(flux: &TcpStream) {
    let _ = flux.set_nonblocking(false);
    let _ = flux.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = flux.set_write_timeout(Some(Duration::from_secs(30)));
}

// ------------------------------------------------------------------ PC (serveur)

/// Ce que le serveur fait des écritures reçues : l'application vérifie ses verrous et recharge.
pub type Ranger = dyn Fn(&[Ecriture]) -> Result<Vec<String>, String> + Send;

pub struct Serveur {
    pub code: String,
    arret: Arc<AtomicBool>,
    pub message: Arc<Mutex<String>>,
}

impl Drop for Serveur {
    fn drop(&mut self) {
        self.arret.store(true, Ordering::Relaxed);
    }
}

fn hexa(octets: &[u8]) -> String {
    octets.iter().map(|o| format!("{o:02x}")).collect()
}

fn depuis_hexa(texte: &str) -> Option<Vec<u8>> {
    if !texte.is_ascii() || !texte.len().is_multiple_of(2) {
        return None;
    }
    (0..texte.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&texte[i..i + 2], 16).ok())
        .collect()
}

/// Adresses du PC sur le réseau local (aucun paquet n'est envoyé pour les trouver).
fn adresses_locales() -> Vec<Ipv4Addr> {
    let mut v = Vec::new();
    for cible in ["192.168.1.1", "10.0.0.1", "172.16.0.1", "8.8.8.8"] {
        let Ok(s) = UdpSocket::bind("0.0.0.0:0") else {
            continue;
        };
        if s.connect((cible, 9)).is_err() {
            continue;
        }
        if let Ok(SocketAddr::V4(a)) = s.local_addr() {
            let ip = *a.ip();
            if (ip.is_private() || ip.is_link_local()) && !v.contains(&ip) {
                v.push(ip);
            }
        }
    }
    v
}

pub fn demarrer(dossier: PathBuf, ranger: Box<Ranger>) -> Result<Serveur, String> {
    let adresses = adresses_locales();
    if adresses.is_empty() {
        return Err("Aucun réseau local trouvé : connectez le PC au Wi-Fi ou à la box".into());
    }
    demarrer_sur(dossier, ranger, "0.0.0.0:0", &adresses)
}

fn demarrer_sur(
    dossier: PathBuf,
    ranger: Box<Ranger>,
    ecoute: &str,
    adresses: &[Ipv4Addr],
) -> Result<Serveur, String> {
    let serveur = TcpListener::bind(ecoute).map_err(|e| format!("Ouverture impossible : {e}"))?;
    serveur.set_nonblocking(true).map_err(|e| e.to_string())?;
    let port = serveur.local_addr().map_err(|e| e.to_string())?.port();
    let cle = ChaCha20Poly1305::generate_key(&mut OsRng);
    let hotes: Vec<String> = adresses.iter().map(|a| a.to_string()).collect();
    let code = format!("{PREFIXE};{};{port};{}", hotes.join(","), hexa(&cle));
    let arret = Arc::new(AtomicBool::new(false));
    let message = Arc::new(Mutex::new("En attente du téléphone…".to_string()));
    let (stop, dit) = (arret.clone(), message.clone());
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let Ok((flux, _)) = serveur.accept() else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            regler(&flux);
            let texte = servir(flux, &cle, &dossier, &ranger).unwrap_or_else(|e| e);
            *dit.lock().unwrap_or_else(|e| e.into_inner()) = texte;
        }
    });
    Ok(Serveur {
        code,
        arret,
        message,
    })
}

fn servir(
    mut flux: TcpStream,
    cle: &chacha20poly1305::Key,
    dossier: &Path,
    ranger: &Ranger,
) -> Result<String, String> {
    let mut session = [0u8; 16];
    session.copy_from_slice(&ChaCha20Poly1305::generate_key(&mut OsRng)[..16]);
    flux.write_all(&session).map_err(|e| e.to_string())?;
    let mut canal = Canal {
        flux,
        chiffre: ChaCha20Poly1305::new(cle),
        session,
    };
    match canal.recevoir::<Demande>(b'c')? {
        Demande::Inventaire => {
            canal.envoyer(b's', &Reponse::Inventaire(inventaire(dossier)))?;
            Ok("Téléphone connecté : répondez aux questions sur le téléphone".into())
        }
        Demande::Ecrire(liste) => match ranger(&liste) {
            Ok(ecrits) => {
                let n = ecrits.len();
                canal.envoyer(b's', &Reponse::Ecrit(ecrits))?;
                Ok(format!(
                    "Synchronisation terminée : {n} fichier(s) mis à jour sur le PC"
                ))
            }
            Err(e) => {
                canal.envoyer(b's', &Reponse::Erreur(e.clone()))?;
                Err(e)
            }
        },
    }
}

// ------------------------------------------------------------------ téléphone (client)

fn connecter(code: &str) -> Result<Canal, String> {
    let invalide = || "Ce QR code n'est pas celui de la synchronisation".to_string();
    let p: Vec<&str> = code.trim().split(';').collect();
    let [prefixe, hotes, port, cle] = p[..] else {
        return Err(invalide());
    };
    let port: u16 = port.parse().map_err(|_| invalide())?;
    let cle = depuis_hexa(cle).filter(|c| c.len() == 32);
    let (PREFIXE, Some(cle)) = (prefixe, cle) else {
        return Err(invalide());
    };
    for hote in hotes.split(',') {
        // seulement le réseau local : un QR code ne doit pas envoyer les campagnes ailleurs
        let Ok(ip) = hote.parse::<Ipv4Addr>() else {
            continue;
        };
        if !(ip.is_private() || ip.is_link_local() || ip.is_loopback()) {
            continue;
        }
        let adresse = SocketAddr::from((ip, port));
        let Ok(mut flux) = TcpStream::connect_timeout(&adresse, Duration::from_secs(4)) else {
            continue;
        };
        regler(&flux);
        let mut session = [0u8; 16];
        if flux.read_exact(&mut session).is_err() {
            continue;
        }
        return Ok(Canal {
            flux,
            chiffre: ChaCha20Poly1305::new_from_slice(&cle).map_err(|_| invalide())?,
            session,
        });
    }
    Err("PC introuvable : même Wi-Fi ? Sur le PC, autorisez l'application dans le pare-feu (réseaux privés)".into())
}

fn demander(code: &str, demande: &Demande) -> Result<Reponse, String> {
    let mut canal = connecter(code)?;
    canal.envoyer(b'c', demande)?;
    match canal.recevoir::<Reponse>(b's')? {
        Reponse::Erreur(e) => Err(e),
        r => Ok(r),
    }
}

/// Que faire d'un fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Rien,
    VersPc,
    VersTelephone,
    Question,
}

/// Décision à partir des empreintes des deux côtés et de la dernière synchronisation.
pub fn decider(tel: Option<&str>, pc: Option<&str>, base: Option<&str>) -> Action {
    match (tel, pc) {
        (t, p) if t == p => Action::Rien,
        // présent d'un seul côté : nouveau, on le copie ; déjà synchronisé, c'est qu'il a été
        // supprimé de l'autre côté, on demande avant de le faire revenir
        (Some(_), None) if base.is_none() => Action::VersPc,
        (None, Some(_)) if base.is_none() => Action::VersTelephone,
        (Some(t), Some(p)) if base == Some(t) && base != Some(p) => Action::VersTelephone,
        (Some(t), Some(p)) if base == Some(p) && base != Some(t) => Action::VersPc,
        _ => Action::Question,
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ligne {
    pub nom: String,
    pub action: Action,
    /// Dates de modification ; absentes si le fichier n'existe pas de ce côté.
    pub modifie_tel: Option<u64>,
    pub modifie_pc: Option<u64>,
}

fn lire_base(dossier: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(chemin_etat(dossier))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn chemin_etat(dossier: &Path) -> PathBuf {
    dossier.parent().unwrap_or(dossier).join(ETAT)
}

type Paire = (Option<Fichier>, Option<Fichier>);

fn paires(dossier: &Path, code: &str) -> Result<BTreeMap<String, Paire>, String> {
    let Reponse::Inventaire(pc) = demander(code, &Demande::Inventaire)? else {
        return Err("Réponse inattendue du PC".into());
    };
    let mut v: BTreeMap<String, Paire> = BTreeMap::new();
    for f in inventaire(dossier) {
        let nom = f.nom.clone();
        v.entry(nom).or_default().0 = Some(f);
    }
    for f in pc.into_iter().filter(|f| nom_valide(&f.nom)) {
        let nom = f.nom.clone();
        v.entry(nom).or_default().1 = Some(f);
    }
    Ok(v)
}

fn action(paire: &Paire, base: Option<&String>) -> Action {
    let h = |f: &Option<Fichier>| f.as_ref().map(|f| empreinte(&f.contenu));
    decider(
        h(&paire.0).as_deref(),
        h(&paire.1).as_deref(),
        base.map(String::as_str),
    )
}

/// Compare les deux côtés sans rien modifier.
pub fn preparer(dossier: &Path, code: &str) -> Result<Vec<Ligne>, String> {
    let base = lire_base(dossier);
    Ok(paires(dossier, code)?
        .into_iter()
        .map(|(nom, p)| Ligne {
            action: action(&p, base.get(&nom)),
            modifie_tel: p.0.as_ref().map(|f| f.modifie),
            modifie_pc: p.1.as_ref().map(|f| f.modifie),
            nom,
        })
        .collect())
}

/// Applique. `choix` répond aux questions : « pc » ou « telephone » (sinon : plus tard).
/// Renvoie (fichiers reçus sur le téléphone, fichiers envoyés au PC).
pub fn appliquer(
    dossier: &Path,
    code: &str,
    choix: &BTreeMap<String, String>,
) -> Result<(usize, usize), String> {
    let mut base = lire_base(dossier);
    let (mut vers_tel, mut vers_pc) = (Vec::new(), Vec::new());
    for (nom, p) in paires(dossier, code)? {
        let mut a = action(&p, base.get(&nom));
        if a == Action::Question {
            a = match choix.get(&nom).map(String::as_str) {
                Some("pc") if p.1.is_some() => Action::VersTelephone,
                Some("telephone") if p.0.is_some() => Action::VersPc,
                _ => continue,
            };
        }
        let (tel, pc) = p;
        match (a, tel, pc) {
            (Action::VersTelephone, tel, Some(pc)) => {
                base.insert(nom.clone(), empreinte(&pc.contenu));
                vers_tel.push(Ecriture {
                    nom,
                    attendu: tel.map(|f| empreinte(&f.contenu)),
                    contenu: pc.contenu,
                });
            }
            (Action::VersPc, Some(tel), pc) => {
                base.insert(nom.clone(), empreinte(&tel.contenu));
                vers_pc.push(Ecriture {
                    nom,
                    attendu: pc.map(|f| empreinte(&f.contenu)),
                    contenu: tel.contenu,
                });
            }
            (Action::Rien, Some(tel), _) => {
                base.insert(nom, empreinte(&tel.contenu));
            }
            _ => {}
        }
    }
    // le PC d'abord : s'il refuse, rien n'a changé nulle part
    let envoyes = vers_pc.len();
    demander(code, &Demande::Ecrire(vers_pc))?;
    let recus = ecrire(dossier, &vers_tel)?.len();
    let json = serde_json::to_string(&base).map_err(|e| e.to_string())?;
    std::fs::write(chemin_etat(dossier), json).map_err(|e| e.to_string())?;
    Ok((recus, envoyes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decisions() {
        use Action::*;
        assert_eq!(decider(Some("a"), Some("a"), None), Rien);
        assert_eq!(decider(Some("a"), None, None), VersPc);
        assert_eq!(decider(None, Some("a"), None), VersTelephone);
        assert_eq!(decider(Some("a"), Some("b"), Some("a")), VersTelephone);
        assert_eq!(decider(Some("b"), Some("a"), Some("a")), VersPc);
        assert_eq!(decider(Some("b"), Some("c"), Some("a")), Question);
        assert_eq!(decider(Some("b"), Some("c"), None), Question);
        assert_eq!(decider(None, Some("a"), Some("a")), Question);
    }

    #[test]
    fn echange_complet_sur_la_boucle_locale() {
        let racine = std::env::temp_dir().join(format!("gpf-synchro-{}", std::process::id()));
        let (pc, tel) = (racine.join("pc/campagnes"), racine.join("tel/campagnes"));
        std::fs::create_dir_all(&pc).unwrap();
        std::fs::create_dir_all(&tel).unwrap();
        std::fs::write(pc.with_file_name(MODELES), "{}").unwrap();
        std::fs::write(tel.with_file_name(MODELES), "{ }").unwrap();

        let cible = pc.clone();
        let serveur = demarrer_sur(
            pc.clone(),
            Box::new(move |e| ecrire(&cible, e)),
            "127.0.0.1:0",
            &[Ipv4Addr::LOCALHOST],
        )
        .unwrap();

        let lignes = preparer(&tel, &serveur.code).unwrap();
        assert_eq!(lignes.len(), 1);
        assert_eq!(lignes[0].action, Action::Question);
        let choix = BTreeMap::from([(MODELES.to_string(), "pc".to_string())]);
        assert_eq!(appliquer(&tel, &serveur.code, &choix).unwrap(), (1, 0));
        assert_eq!(
            std::fs::read_to_string(tel.with_file_name(MODELES)).unwrap(),
            "{}"
        );

        // modifié sur le téléphone seulement : envoyé au PC sans question
        std::fs::write(tel.with_file_name(MODELES), "{  }").unwrap();
        assert_eq!(
            appliquer(&tel, &serveur.code, &BTreeMap::new()).unwrap(),
            (0, 1)
        );
        assert_eq!(
            std::fs::read_to_string(pc.with_file_name(MODELES)).unwrap(),
            "{  }"
        );

        // mauvaise clé
        let faux = format!(
            "{}{}",
            &serveur.code[..serveur.code.len() - 64],
            "0".repeat(64)
        );
        assert!(preparer(&tel, &faux).is_err());
        let _ = std::fs::remove_dir_all(racine);
    }
}
