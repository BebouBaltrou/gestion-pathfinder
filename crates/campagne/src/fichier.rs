//! Sauvegarde d'une campagne dans un fichier JSON lisible.
//!
//! Écriture atomique (fichier temporaire puis renommage) et copie de sécurité `.bak`
//! de la version précédente.

use crate::Campagne;
use std::path::Path;

/// Version du format de fichier ; à incrémenter en cas de changement incompatible.
///
/// - 1 : montants en pa, sans mode aventure ;
/// - 2 : mode aventure ;
/// - 3 : montants en pièces de cuivre (`{"pc": n}`) et inventaire. Les montants de l'ancien
///   format (`{"pa": n}`) sont convertis à la lecture.
///
/// Toute nouvelle version ajoute son étape de migration dans la fonction `migrer`.
pub const FORMAT: u32 = 3;

#[derive(serde::Serialize, serde::Deserialize)]
struct Fichier {
    format: u32,
    application: String,
    campagne: Campagne,
}

/// En-tête d'un fichier : seul le numéro de format est lu, pour choisir les migrations.
#[derive(serde::Deserialize)]
struct Entete {
    format: u32,
}

#[derive(Debug)]
pub enum ErreurFichier {
    Io(std::io::Error),
    Json(serde_json::Error),
    /// Fichier écrit dans un format plus récent que celui que cette version sait lire.
    FormatInconnu(u32),
}

impl std::fmt::Display for ErreurFichier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErreurFichier::Io(e) => write!(f, "erreur de fichier : {e}"),
            ErreurFichier::Json(e) => write!(f, "fichier illisible : {e}"),
            ErreurFichier::FormatInconnu(v) => write!(
                f,
                "ce fichier est au format {v}, écrit par une version plus récente de \
                 l'application ; cette version ne lit que les formats 1 à {FORMAT}. \
                 Mettez l'application à jour pour l'ouvrir."
            ),
        }
    }
}

impl std::error::Error for ErreurFichier {}

pub fn vers_json(c: &Campagne) -> Result<String, ErreurFichier> {
    let f = Fichier {
        format: FORMAT,
        application: "gestion-pathfinder".into(),
        campagne: c.clone(),
    };
    serde_json::to_string_pretty(&f).map_err(ErreurFichier::Json)
}

pub fn depuis_json(s: &str) -> Result<Campagne, ErreurFichier> {
    // Un champ « format » absent ou invalide fait échouer la lecture, comme auparavant.
    let entete: Entete = serde_json::from_str(s).map_err(ErreurFichier::Json)?;
    let f: Fichier = if entete.format == FORMAT {
        // Format courant : lecture directe, sans détour.
        serde_json::from_str(s).map_err(ErreurFichier::Json)?
    } else {
        let valeur: serde_json::Value = serde_json::from_str(s).map_err(ErreurFichier::Json)?;
        let valeur = migrer(entete.format, valeur)?;
        // Relecture depuis le texte JSON migré : exactement le même chemin de lecture que pour
        // un fichier au format courant.
        let texte = serde_json::to_string(&valeur).map_err(ErreurFichier::Json)?;
        serde_json::from_str(&texte).map_err(ErreurFichier::Json)?
    };
    Ok(f.campagne)
}

/// Fait passer le contenu d'un fichier du format `format_lu` au format courant [`FORMAT`], en
/// appliquant dans l'ordre chaque étape « n vers n + 1 ». Un format plus récent est refusé.
fn migrer(
    format_lu: u32,
    mut valeur: serde_json::Value,
) -> Result<serde_json::Value, ErreurFichier> {
    if format_lu > FORMAT {
        return Err(ErreurFichier::FormatInconnu(format_lu));
    }
    // Le format 0 n'a jamais existé ; il a toujours été accepté et se lit comme le format 1.
    let mut version = format_lu.max(1);
    while version < FORMAT {
        valeur = match version {
            1 => migrer_1_vers_2(valeur),
            2 => migrer_2_vers_3(valeur),
            // Une étape manquante est une erreur de programmation : on refuse plutôt que de
            // lire un fichier mal converti.
            _ => return Err(ErreurFichier::FormatInconnu(format_lu)),
        };
        version += 1;
    }
    if let Some(objet) = valeur.as_object_mut() {
        objet.insert("format".to_string(), serde_json::Value::from(FORMAT));
    }
    Ok(valeur)
}

/// Format 1 vers 2 : rien à convertir. Le format 2 n'a fait qu'ajouter les événements du mode
/// aventure ; un journal du format 1 n'en contient pas et se lit tel quel.
fn migrer_1_vers_2(valeur: serde_json::Value) -> serde_json::Value {
    valeur
}

/// Format 2 vers 3 : montants en pa (`{"pa": n}`) devenus des pc (`{"pc": n × 10}`).
///
/// Rien à réécrire ici : la conversion est faite à la lecture par le type `Montant` lui-même
/// (`domaine::monnaie`, qui accepte `{"pa": n}`). Elle y est guidée par le type, alors qu'une
/// réécriture du JSON ici devrait deviner les montants à la seule forme `{"pa": n}`, au risque
/// de toucher d'autres données. Les événements d'inventaire, ajoutés au format 3, sont simplement
/// absents d'un ancien journal.
fn migrer_2_vers_3(valeur: serde_json::Value) -> serde_json::Value {
    valeur
}

pub fn enregistrer(c: &Campagne, chemin: &Path) -> Result<(), ErreurFichier> {
    let json = vers_json(c)?;
    if let Some(dossier) = chemin.parent() {
        std::fs::create_dir_all(dossier).map_err(ErreurFichier::Io)?;
    }
    let tmp = chemin.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(ErreurFichier::Io)?;
    if chemin.exists() {
        let _ = std::fs::copy(chemin, chemin.with_extension("json.bak"));
    }
    std::fs::rename(&tmp, chemin).map_err(ErreurFichier::Io)
}

pub fn charger(chemin: &Path) -> Result<Campagne, ErreurFichier> {
    let s = std::fs::read_to_string(chemin).map_err(ErreurFichier::Io)?;
    depuis_json(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn montant_ancien_format_en_pa_est_converti() {
        use domaine::Montant;
        let ancien: Montant = serde_json::from_str(r#"{"pa":47}"#).unwrap();
        assert_eq!(ancien, Montant::pa(47));
        let nouveau: Montant = serde_json::from_str(r#"{"pc":473}"#).unwrap();
        assert_eq!(nouveau, Montant::pc(473));
        assert!(serde_json::from_str::<Montant>("{}").is_err());
        assert_eq!(
            serde_json::to_string(&Montant::pa(47)).unwrap(),
            r#"{"pc":470}"#
        );
    }
    use crate::evenements::Evenement;
    use crate::modele::*;
    use domaine::Montant;

    #[test]
    fn aller_retour_json() {
        let r = regles::referentiel_officiel();
        let mut c = Campagne::nouvelle("Kingmaker");
        let pj = c.nouvel_id_personnage();
        c.executer(
            Evenement::PersonnageCree {
                id: pj,
                nom: "Amiri".into(),
                compte_initial: Montant::po(50),
                prestige: None,
            },
            &r,
        )
        .unwrap();
        let l = c.nouvel_id_localite();
        c.executer(
            Evenement::LocaliteCreee {
                id: l,
                nom: "Restov".into(),
                genre: "ville".into(),
                population: Some(14_000),
                categorie: CategorieLocalite::Officielle {
                    id: "grande-ville".into(),
                },
                notes: "Brevoy".into(),
            },
            &r,
        )
        .unwrap();
        c.executer(
            Evenement::InjectionPo {
                pj,
                localite: l,
                montant: Montant::pa(255),
            },
            &r,
        )
        .unwrap();
        c.annuler();
        let json = vers_json(&c).unwrap();
        let mut c2 = depuis_json(&json).unwrap();
        assert_eq!(c2.journal, c.journal);
        assert_eq!(c2.curseur, 2);
        assert_eq!(c2.etat(&r), c.etat(&r));
        assert!(c2.peut_retablir());

        let d = std::env::temp_dir().join(format!("gp-test-{}", std::process::id()));
        let f = d.join("campagne.json");
        enregistrer(&c, &f).unwrap();
        enregistrer(&c, &f).unwrap();
        assert!(f.with_extension("json.bak").exists());
        assert_eq!(charger(&f).unwrap().journal, c.journal);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Petite campagne : un PJ avec 50 po, une localité.
    fn petite_campagne(r: &regles::Referentiel) -> Campagne {
        let mut c = Campagne::nouvelle("Migration");
        let pj = c.nouvel_id_personnage();
        c.executer(
            Evenement::PersonnageCree {
                id: pj,
                nom: "Amiri".into(),
                compte_initial: Montant::po(50),
                prestige: None,
            },
            r,
        )
        .unwrap();
        let l = c.nouvel_id_localite();
        c.executer(
            Evenement::LocaliteCreee {
                id: l,
                nom: "Restov".into(),
                genre: "ville".into(),
                population: None,
                categorie: CategorieLocalite::Officielle {
                    id: "grande-ville".into(),
                },
                notes: String::new(),
            },
            r,
        )
        .unwrap();
        c
    }

    #[test]
    fn anciens_formats_migres_et_charges() {
        let r = regles::referentiel_officiel();
        let mut c = petite_campagne(&r);
        let actuel = vers_json(&c).unwrap();
        // 50 po = 500 pa = 5000 pc : un ancien fichier stockait {"pa": 500}.
        assert!(actuel.contains(r#""pc": 5000"#));
        assert!(actuel.contains(&format!(r#""format": {FORMAT}"#)));
        for ancien_format in [1, 2] {
            let ancien = actuel.replace(r#""pc": 5000"#, r#""pa": 500"#).replace(
                &format!(r#""format": {FORMAT}"#),
                &format!(r#""format": {ancien_format}"#),
            );
            let mut lue = depuis_json(&ancien).unwrap();
            assert_eq!(lue.journal, c.journal);
            assert_eq!(lue.curseur, c.curseur);
            assert_eq!(lue.etat(&r), c.etat(&r));
            // Réenregistré, il passe au format courant.
            assert_eq!(vers_json(&lue).unwrap(), actuel);
        }
    }

    #[test]
    fn migrer_applique_la_chaine_jusqu_au_format_courant() {
        let valeur = serde_json::json!({ "format": 1, "autre": true });
        let migree = migrer(1, valeur).unwrap();
        assert_eq!(migree["format"], serde_json::json!(FORMAT));
        assert_eq!(migree["autre"], serde_json::json!(true));
    }

    #[test]
    fn format_futur_refuse_avec_un_message_clair() {
        let r = regles::referentiel_officiel();
        let c = petite_campagne(&r);
        let futur = vers_json(&c).unwrap().replace(
            &format!(r#""format": {FORMAT}"#),
            &format!(r#""format": {}"#, FORMAT + 1),
        );
        let erreur = depuis_json(&futur).unwrap_err();
        assert!(matches!(erreur, ErreurFichier::FormatInconnu(v) if v == FORMAT + 1));
        let message = erreur.to_string();
        assert!(message.contains(&format!("format {}", FORMAT + 1)));
        assert!(message.contains("plus récente"));
    }

    #[test]
    fn format_absent_refuse_comme_avant() {
        let r = regles::referentiel_officiel();
        let c = petite_campagne(&r);
        let sans_format = vers_json(&c)
            .unwrap()
            .replace(&format!(r#""format": {FORMAT},"#), "");
        assert!(!sans_format.contains(r#""format""#));
        assert!(matches!(
            depuis_json(&sans_format),
            Err(ErreurFichier::Json(_))
        ));
    }

    #[test]
    fn format_courant_aller_retour_identique() {
        let r = regles::referentiel_officiel();
        let mut c = petite_campagne(&r);
        let json = vers_json(&c).unwrap();
        let mut lue = depuis_json(&json).unwrap();
        assert_eq!(lue.journal, c.journal);
        assert_eq!(lue.etat(&r), c.etat(&r));
        assert_eq!(vers_json(&lue).unwrap(), json);
    }
}
