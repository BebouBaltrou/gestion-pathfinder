//! Commandes du mode aventure et du mode combat : ce fichier ne fait que relier l'interface au
//! cœur (`aventure`, `combat`, `campagne::aventure`, `vues::aventure`).
//!
//! Le combat vit dans une copie de travail séparée de la campagne : il est sauvegardé après chaque
//! action dans `<campagne>.combat.json` (écriture atomique) et n'entre dans le journal de la
//! campagne qu'une fois validé (un seul événement `CombatValide`).

use crate::session::{Retour, Session};
use crate::{session, S};
use aventure::{EvenementAventure, IdPj};
use campagne::evenements::{BilanCombatPj, Evenement};
use campagne::modele::IdPersonnage;
use combat::{ActionCombat, Combat, Validation};
use domaine::Montant;
use fiches::journal::EvenementFiche;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use temps::{Duree, IdEffet};
use vues::aventure as va;

impl Session {
    fn chemin_combat(&self) -> Option<PathBuf> {
        self.chemin
            .as_ref()
            .map(|p| p.with_extension("combat.json"))
    }

    fn contextes(&mut self) -> BTreeMap<IdPj, aventure::ContextePj> {
        match self.campagne.as_mut() {
            Some(c) => c.etat(&self.r).contextes_aventure(),
            None => BTreeMap::new(),
        }
    }

    /// Familiers des PJ de la campagne (fiches de combat), pour le début d'un combat.
    fn familiers(&mut self) -> Vec<(IdPj, fiches::convocation::Creature)> {
        match self.campagne.as_mut() {
            Some(c) => c.etat(&self.r).familiers_aventure(),
            None => Vec::new(),
        }
    }

    /// Reprend un combat interrompu (fichier à côté de la campagne), s'il y en a un.
    pub fn recharger_combat(&mut self) -> Result<bool, String> {
        let Some(chemin) = self.chemin_combat() else {
            return Ok(false);
        };
        if !chemin.exists() {
            return Ok(false);
        }
        let contextes = self.contextes();
        let ctx = |id: IdPj| contextes.get(&id).cloned();
        let c = combat::persistance::charger(&chemin, &ctx)?;
        self.combat = Some(c);
        Ok(true)
    }

    /// Sauvegarde le combat après une action (jamais pendant une simulation).
    fn sauver_combat(&self) -> Result<(), String> {
        if self.simulation.is_some() {
            return Ok(());
        }
        match (&self.combat, self.chemin_combat()) {
            (Some(c), Some(p)) => {
                if let Some(d) = p.parent() {
                    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
                }
                combat::persistance::sauvegarder(c, &p)
                    .map_err(|e| format!("Enregistrement du combat impossible : {e}"))
            }
            _ => Ok(()),
        }
    }

    fn supprimer_fichier_combat(&self) {
        if let Some(p) = self.chemin_combat() {
            let _ = std::fs::remove_file(p);
        }
    }

    /// Applique une action au combat, puis le sauvegarde.
    fn agir_en_combat(
        &mut self,
        f: impl FnOnce(
            &mut Combat,
            &dyn Fn(IdPj) -> Option<aventure::ContextePj>,
        ) -> Result<String, String>,
    ) -> Retour {
        if self.combat.is_none() {
            return Retour::erreur("Aucun combat en cours");
        }
        let contextes = self.contextes();
        let ctx = |id: IdPj| contextes.get(&id).cloned();
        let c = self.combat.as_mut().expect("vérifié ci-dessus");
        match f(c, &ctx) {
            Ok(m) => match self.sauver_combat() {
                Ok(()) => Retour::ok(m),
                Err(e) => Retour::erreur(e),
            },
            Err(e) => Retour::erreur(e),
        }
    }
}

// ------------------------------------------------------------------ aventure

#[tauri::command]
pub fn aventure_vue(s: S) -> va::AventureVue {
    session(&s)
        .avec_etat(va::aventure)
        .expect("une campagne est ouverte")
}

#[tauri::command]
pub fn aventure_demarrer(
    s: S,
    heure: u32,
    minute: u32,
    survie: bool,
    degats_massifs: bool,
) -> Retour {
    session(&s).executer(
        Evenement::AventureDemarree {
            heure,
            minute,
            survie,
            degats_massifs,
        },
        &format!("Aventure démarrée à {heure:02}:{minute:02}"),
    )
}

#[tauri::command]
pub fn aventure_terminer(s: S) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur("Terminez ou abandonnez d'abord le combat en cours");
    }
    x.executer(Evenement::AventureTerminee, "Aventure terminée")
}

/// Événement d'aventure (temps, santé, effets, repos, objets, ressources…).
#[tauri::command]
pub fn aventure_evenement(s: S, evenement: EvenementAventure) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur(
            "Un combat est en cours : l'aventure reprend à sa fin (validation ou abandon)",
        );
    }
    let message = evenement.description();
    x.executer(Evenement::Aventure(evenement), &message)
}

/// Ce qu'un recul de l'horloge toucherait (rien n'est modifié).
#[tauri::command]
pub fn aventure_apercu_recul(s: S, instant: i64) -> Option<va::ReculVue> {
    session(&s)
        .avec_etat(|e| va::apercu_recul(e, instant))
        .flatten()
}

/// Calcule les usages quotidiens des pouvoirs de lignage du personnage (3 + Charisme, paliers…).
#[tauri::command]
pub fn aventure_actualiser_ressources(s: S, pj: u32) -> Retour {
    let mut x = session(&s);
    let Some(ressources) = x.avec_etat(|e| {
        let etat = e.fiche_de(IdPersonnage(pj))?;
        let v = etat.fiche.calculer(fiches::Referentiel::partage()).ok()?;
        let mut liste = Vec::new();
        // pouvoirs de lignage (ensorceleur)
        if let Some(lignage) = etat.fiche.lignage.clone() {
            let niveau = etat.fiche.niveau_de_classe("ensorceleur");
            let cha = v
                .modificateurs
                .get(&fiches::Carac::Cha)
                .copied()
                .unwrap_or(0);
            liste.extend(aventure::ressources_de_lignage(&lignage, niveau, cha));
        }
        // pouvoirs de classe limités par jour (forme animale du druide, canalisation…)
        for p in &v.pouvoirs {
            if let Some(max) = p.max.and_then(|m| u32::try_from(m).ok()).filter(|m| *m > 0) {
                liste.push((
                    p.cle.clone(),
                    aventure::Ressource {
                        unite: aventure::UniteRessource::Utilisations,
                        max,
                        utilisees: 0,
                        source: format!("{}{}", aventure::POUVOIR_DE_CLASSE, p.nom),
                    },
                ));
            }
        }
        Some(liste)
    }) else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let Some(ressources) = ressources else {
        return Retour::erreur("Fiche de personnage introuvable ou illisible");
    };
    if ressources.is_empty() {
        return Retour::erreur("Aucun pouvoir à utilisations quotidiennes à ce niveau");
    }
    x.executer(
        Evenement::Aventure(EvenementAventure::RessourcesDefinies { pj, ressources }),
        "Ressources quotidiennes mises à jour",
    )
}

// -------------------------------------------------------------------- combat

#[tauri::command]
pub fn combat_vue(s: S) -> Option<va::CombatVue> {
    let mut x = session(&s);
    let c = x.combat.clone()?;
    x.avec_etat(|e| va::combat(e, &c))
}

#[tauri::command]
pub fn combat_demarrer(s: S, engages: Vec<u32>) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur("Un combat est déjà en cours");
    }
    let Some(base) = x.avec_etat(|e| e.aventure.clone()).flatten() else {
        return Retour::erreur("Démarrez d'abord l'aventure");
    };
    let contextes = x.contextes();
    let ctx = |id: IdPj| contextes.get(&id).cloned();
    let familiers = x.familiers();
    match Combat::nouveau_avec_familiers(&base, engages, familiers, &ctx) {
        Ok(c) => {
            x.combat = Some(c);
            match x.sauver_combat() {
                Ok(()) => Retour::ok("Combat commencé : saisissez les initiatives"),
                Err(e) => Retour::erreur(e),
            }
        }
        Err(e) => Retour::erreur(e.to_string()),
    }
}

#[tauri::command]
pub fn combat_action(s: S, action: ActionCombat) -> Retour {
    session(&s).agir_en_combat(|c, ctx| {
        c.appliquer(action, ctx).map_err(|e| e.to_string())?;
        Ok(c.etat()
            .journal
            .last()
            .map_or_else(|| "Fait".to_string(), |j| j.texte.clone()))
    })
}

#[tauri::command]
pub fn combat_annuler(s: S) -> Retour {
    session(&s).agir_en_combat(|c, ctx| match c.annuler(ctx) {
        Ok(true) => Ok("Action du combat annulée".into()),
        Ok(false) => Err("Rien à annuler dans le combat".into()),
        Err(e) => Err(e.to_string()),
    })
}

#[tauri::command]
pub fn combat_retablir(s: S) -> Retour {
    session(&s).agir_en_combat(|c, ctx| match c.retablir(ctx) {
        Ok(true) => Ok("Action du combat rétablie".into()),
        Ok(false) => Err("Rien à rétablir dans le combat".into()),
        Err(e) => Err(e.to_string()),
    })
}

/// Ce qu'il faut savoir (et lancer) avant de lancer un sort.
#[tauri::command]
pub fn combat_apercu_sort(
    s: S,
    pj: u32,
    sort: String,
    metamagies: Vec<String>,
    niveau_heighten: Option<u32>,
) -> Result<va::ApercuSortVue, String> {
    let mut x = session(&s);
    let contextes = x.contextes();
    let ctx = |id: IdPj| contextes.get(&id).cloned();
    let c = x.combat.as_ref().ok_or("Aucun combat en cours")?;
    c.etat()
        .apercu_sort(pj, &sort, &metamagies, niveau_heighten, &ctx)
        .map(|a| va::apercu_sort(&a))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn combat_apercu_fin(s: S) -> Result<va::ApercuFinVue, String> {
    let mut x = session(&s);
    let contextes = x.contextes();
    let ctx = |id: IdPj| contextes.get(&id).cloned();
    let c = x.combat.clone().ok_or("Aucun combat en cours")?;
    let f = c.apercu_fin(&ctx).map_err(|e| e.to_string())?;
    x.avec_etat(|e| va::apercu_fin(e, &f))
        .ok_or_else(|| "Aucune campagne ouverte".to_string())
}

#[derive(Debug, Deserialize)]
#[serde(tag = "genre", rename_all = "snake_case")]
pub enum ValidationDto {
    Tout,
    Partiel { pjs: Vec<u32> },
    Abandon,
}

/// Récompenses saisies à la fin du combat (XP, or, objets) : elles entrent dans la campagne avec le
/// combat, en un seul bloc annulable.
#[derive(Debug, Default, Deserialize)]
pub struct Recompenses {
    /// XP gagnés par personnage (le total est saisi ou calculé d'après les FP, puis partagé).
    #[serde(default)]
    pub xp: Vec<(u32, u32)>,
    #[serde(default)]
    pub motif: String,
    /// Pièces d'or ramassées : (personnage qui les garde, montant en po).
    #[serde(default)]
    pub or: Vec<(u32, i64)>,
    /// Objets ramassés : (personnage qui les porte, objet).
    #[serde(default)]
    pub objets: Vec<(u32, aventure::Consommable)>,
}

/// Fin du combat : on le valide (pour tous, ou certains personnages seulement) ou on l'abandonne.
#[tauri::command]
pub fn combat_terminer(
    s: S,
    validation: ValidationDto,
    contestations: Vec<(IdEffet, Duree)>,
    recompenses: Option<Recompenses>,
) -> Retour {
    let mut x = session(&s);
    let Some(c) = x.combat.clone() else {
        return Retour::erreur("Aucun combat en cours");
    };
    let v = match validation {
        ValidationDto::Tout => Validation::Tout,
        ValidationDto::Partiel { pjs } => Validation::Partiel(pjs),
        ValidationDto::Abandon => Validation::Abandon,
    };
    if v == Validation::Abandon {
        x.combat = None;
        x.supprimer_fichier_combat();
        return Retour::ok("Combat abandonné : rien n'a changé dans la campagne");
    }
    let contextes = x.contextes();
    let ctx = |id: IdPj| contextes.get(&id).cloned();
    let res = match c.valider(&v, &contestations, &ctx) {
        Ok(r) => r,
        Err(e) => return Retour::erreur(e.to_string()),
    };
    let apercu = match c.apercu_fin(&ctx) {
        Ok(a) => a,
        Err(e) => return Retour::erreur(e.to_string()),
    };
    let e = c.etat();
    let rounds = e.rounds_joues;
    let sorts: u32 = e.stats.values().map(|st| st.sorts_lances).sum();
    let resume = format!("{rounds} round(s), {sorts} sort(s) lancé(s)");
    let bilan: Vec<BilanCombatPj> = apercu
        .par_pj
        .iter()
        .map(|r| BilanCombatPj {
            pj: r.pj,
            pv_avant: r.pv_avant,
            pv_apres: r.pv_apres,
            degats_subis: r.stats.degats_subis,
            soins_recus: r.stats.soins_recus,
            degats_infliges: r.stats.degats_infliges,
            sorts_lances: r.stats.sorts_lances,
            objets_utilises: r.stats.objets_utilises,
        })
        .collect();
    let journal: Vec<(u32, String)> = e
        .journal
        .iter()
        .map(|j| (j.round, j.texte.clone()))
        .collect();
    let actions = serde_json::to_string(&c.actions[..c.curseur]).unwrap_or_else(|_| "[]".into());
    let validation_combat = Evenement::CombatValide {
        aventure: Box::new(res.aventure),
        fiche: res.sortie.fiche,
        minuits: res.sortie.minuits,
        resume: resume.clone(),
        rounds,
        bilan,
        journal,
        actions,
    };
    // Récompenses : XP sur les fiches, or sur les comptes, objets dans les inventaires.
    let r = recompenses.unwrap_or_default();
    let motif = if r.motif.trim().is_empty() {
        "combat".to_string()
    } else {
        r.motif.trim().to_string()
    };
    let mut evenements = vec![validation_combat];
    for (pj, xp) in &r.xp {
        if *xp > 0 {
            evenements.push(Evenement::Fiche {
                pj: IdPersonnage(*pj),
                evenement: EvenementFiche::XpGagnes {
                    nombre: *xp,
                    motif: motif.clone(),
                },
            });
        }
    }
    for (pj, po) in &r.or {
        if *po != 0 {
            evenements.push(Evenement::AjustementCompte {
                pj: IdPersonnage(*pj),
                delta: Montant::po(*po),
                motif: format!("Butin ({motif})"),
            });
        }
    }
    for (pj, objet) in &r.objets {
        evenements.push(Evenement::Aventure(EvenementAventure::ObjetAjoute {
            pj: *pj,
            objet: objet.clone(),
        }));
    }
    let ev = if evenements.len() == 1 {
        evenements.remove(0)
    } else {
        Evenement::Groupe {
            libelle: format!("Fin du combat et récompenses ({resume})"),
            evenements,
        }
    };
    let retour = x.executer(ev, &format!("Combat validé ({resume})"));
    if retour.ok {
        x.combat = None;
        x.supprimer_fichier_combat();
    }
    retour
}

/// XP d'un combat d'après les FP des créatures vaincues (Core p. 397) et part de chaque personnage (p. 399).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XpVue {
    pub total: u32,
    pub par_personnage: u32,
}

#[tauri::command]
pub fn combat_xp(fps: Vec<String>, personnages: u32) -> Result<XpVue, String> {
    let total = combat::xp::xp_total(&fps)?;
    Ok(XpVue {
        total,
        par_personnage: combat::xp::par_personnage(total, personnages),
    })
}

#[tauri::command]
pub fn catalogue_fp() -> Vec<String> {
    combat::xp::facteurs_de_puissance()
}

/// Combats validés et statistiques de la campagne.
#[tauri::command]
pub fn combat_historique(s: S) -> va::HistoriqueVue {
    session(&s)
        .avec_etat(va::historique)
        .expect("une campagne est ouverte")
}

/// Écrit l'export d'un combat validé : un fichier Markdown lisible et un fichier JSON des actions
/// (avec les dés saisis) dans le dossier `exports` à côté des campagnes. Renvoie les chemins.
#[tauri::command]
pub fn combat_exporter(s: S, numero: u32) -> Result<Vec<String>, String> {
    let mut x = session(&s);
    let nom = x
        .campagne
        .as_ref()
        .map(|c| c.nom.clone())
        .ok_or("Aucune campagne ouverte")?;
    let (md, json) = x
        .avec_etat(|e| {
            (
                va::exporter_markdown(e, numero, &nom),
                va::exporter_actions(e, numero),
            )
        })
        .ok_or("Aucune campagne ouverte")?;
    let (Some(md), Some(json)) = (md, json) else {
        return Err(format!("Le combat n° {numero} n'existe pas"));
    };
    let dossier = x.dossier.join("exports");
    std::fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
    let base: String = nom
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let chemin_md = dossier.join(format!("{base}-combat-{numero}.md"));
    let chemin_json = dossier.join(format!("{base}-combat-{numero}.json"));
    std::fs::write(&chemin_md, md).map_err(|e| e.to_string())?;
    std::fs::write(&chemin_json, json).map_err(|e| e.to_string())?;
    Ok(vec![
        chemin_md.to_string_lossy().to_string(),
        chemin_json.to_string_lossy().to_string(),
    ])
}

#[tauri::command]
pub fn catalogue_actions() -> Vec<combat::catalogue::ActionDef> {
    combat::catalogue::catalogue()
}

/// Les 34 états du Core (identifiant, nom français) pour les choisir dans l'interface.
#[tauri::command]
pub fn catalogue_etats() -> Vec<(String, String)> {
    fiches::Referentiel::partage()
        .etats
        .iter()
        .map(|e| (e.id.clone(), e.nom.clone()))
        .collect()
}

/// Règles optionnelles de combat connues (registre de données, avec leur source).
#[tauri::command]
pub fn catalogue_regles() -> Vec<combat::regles::RegleOptionnelle> {
    combat::regles::catalogue().to_vec()
}

// ------------------------------------------------------- convocations et formes

/// Créature qui peut être convoquée par un sort de convocation donné.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionCreature {
    pub nom: String,
    pub fp: String,
    pub niveau: u32,
    pub pv: i32,
    pub ca: i32,
    pub init: i32,
    /// Nombre de créatures possibles (plage du dé comprise).
    pub nombre_min: u32,
    pub nombre_max: u32,
}

#[tauri::command]
pub fn combat_convocations(niveau: u32) -> Vec<OptionCreature> {
    let r = fiches::Referentiel::partage();
    r.convocations
        .options_pour(niveau)
        .into_iter()
        .map(|o| {
            let c = &r.convocations.creatures[o.creature];
            let (nombre_min, nombre_max) = o.nombre.intervalle();
            OptionCreature {
                nom: c.nom.clone(),
                fp: c.fp.clone(),
                niveau: c.niveau,
                pv: c.pv,
                ca: c.ca,
                init: c.init,
                nombre_min,
                nombre_max,
            }
        })
        .collect()
}

/// Forme qu'un sort de forme permet de prendre.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormeOption {
    pub id: String,
    pub nom: String,
    pub texte: String,
}

#[tauri::command]
pub fn combat_formes(sort: String) -> Vec<FormeOption> {
    fiches::Referentiel::partage()
        .formes
        .iter()
        .filter(|f| f.sort_en.eq_ignore_ascii_case(&sort))
        .map(|f| FormeOption {
            id: f.id.clone(),
            nom: f.nom.clone(),
            texte: f.texte.clone(),
        })
        .collect()
}

/// Forme que le pouvoir de forme animale du druide permet de prendre (toutes les formes du livre).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormePouvoir {
    pub id: String,
    pub nom: String,
    pub sort: String,
    pub taille: Option<String>,
    pub niveau_druide: u32,
    pub texte: String,
}

/// Formes permises au personnage `pj` : celles dont le niveau de druide est atteint.
#[tauri::command]
pub fn combat_formes_animales(s: S, pj: u32) -> Vec<FormePouvoir> {
    let mut x = session(&s);
    let nc = x.contextes().get(&pj).map_or(0, |c| c.niveau_druide);
    fiches::Referentiel::partage()
        .formes
        .iter()
        .filter(|f| f.niveau_druide <= nc)
        .map(|f| FormePouvoir {
            id: f.id.clone(),
            nom: f.nom.clone(),
            sort: f.sort_en.clone(),
            taille: f.taille.clone(),
            niveau_druide: f.niveau_druide,
            texte: f.texte.clone(),
        })
        .collect()
}

/// Utilisation d'un objet hors combat, telle que saisie par l'interface (noms en camelCase).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilisationHorsCombat {
    pub pj: IdPj,
    pub objet: u64,
    #[serde(default)]
    pub resultat_de: Option<i32>,
    #[serde(default)]
    pub niveau_de_lanceur: Option<u32>,
    #[serde(default)]
    pub charges: u32,
}

/// Potion, parchemin, baguette ou bâton utilisé hors combat : soins ou dégâts d'après les dés
/// saisis, effets (bonus, états) et dépense, enregistrés d'un bloc.
#[tauri::command]
pub fn aventure_utiliser_objet(s: S, utilisation: UtilisationHorsCombat) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur(
            "Un combat est en cours : l'aventure reprend à sa fin (validation ou abandon)",
        );
    }
    let Some(etat) = x.avec_etat(|e| e.aventure.clone()).flatten() else {
        return Retour::erreur("Aucune aventure en cours");
    };
    let contextes = x.contextes();
    let params = combat::ParamsObjet {
        pj: utilisation.pj,
        objet: utilisation.objet,
        resultat_de: utilisation.resultat_de,
        niveau_de_lanceur: utilisation.niveau_de_lanceur,
        charges: utilisation.charges,
        cibles: vec![utilisation.pj],
        ..Default::default()
    };
    let sortie = match combat::evenements_objet_hors_combat(&etat, &params, &|id| {
        contextes.get(&id).cloned()
    }) {
        Ok(s) => s,
        Err(e) => return Retour::erreur(e.to_string()),
    };
    let message = if sortie.notes.is_empty() {
        "Objet utilisé".to_string()
    } else {
        sortie.notes.join(" ")
    };
    let evenements = sortie
        .evenements
        .into_iter()
        .map(Evenement::Aventure)
        .collect();
    x.executer(
        Evenement::Groupe {
            libelle: "Utiliser un objet (hors combat)".into(),
            evenements,
        },
        &message,
    )
}

/// Recharge d'un bâton hors combat (Core p. 491). Le coût (emplacement du niveau du sort) est
/// calculé par le cœur ; rien n'est saisi.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RechargeBaton {
    pub pj: IdPj,
    pub objet: u64,
}

#[tauri::command]
pub fn aventure_recharger_baton(s: S, recharge: RechargeBaton) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur(
            "Un combat est en cours : l'aventure reprend à sa fin (validation ou abandon)",
        );
    }
    let Some(etat) = x.avec_etat(|e| e.aventure.clone()).flatten() else {
        return Retour::erreur("Aucune aventure en cours");
    };
    let contextes = x.contextes();
    let params = combat::ParamsRecharge {
        pj: recharge.pj,
        objet: recharge.objet,
    };
    let sortie = match combat::recharge_baton(&etat, &params, &|id| contextes.get(&id).cloned()) {
        Ok(s) => s,
        Err(e) => return Retour::erreur(e.to_string()),
    };
    let message = sortie.notes.join(" ");
    let mut evenements: Vec<Evenement> = Vec::new();
    if let Some(fiche) = sortie.fiche {
        evenements.push(Evenement::Fiche {
            pj: IdPersonnage(recharge.pj),
            evenement: fiche,
        });
    }
    evenements.extend(sortie.evenements.into_iter().map(Evenement::Aventure));
    x.executer(
        Evenement::Groupe {
            libelle: "Recharger un bâton".into(),
            evenements,
        },
        &message,
    )
}

/// Sort lancé hors combat, tel que saisi par l'interface (noms en camelCase).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LancementHorsCombat {
    pub pj: IdPj,
    /// Nom anglais du catalogue.
    pub sort: String,
    #[serde(default)]
    pub cibles: Vec<IdPj>,
    #[serde(default)]
    pub resultat_de: Option<i32>,
    #[serde(default)]
    pub echec_arcanique_d100: Option<i32>,
    #[serde(default)]
    pub duree: Option<Duree>,
    #[serde(default)]
    pub choix_energie: Option<String>,
}

/// Sort lancé hors combat (lanceurs qui préparent ou spontanés) : emplacement dépensé dans la
/// fiche, soins ou dégâts d'après les dés saisis, effets ajoutés à l'aventure. Un seul groupe.
#[tauri::command]
pub fn aventure_lancer_sort(s: S, lancement: LancementHorsCombat) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur(
            "Un combat est en cours : l'aventure reprend à sa fin (validation ou abandon)",
        );
    }
    let contextes = x.contextes();
    let params = combat::ParamsLancer {
        pj: lancement.pj,
        sort: lancement.sort,
        cibles: if lancement.cibles.is_empty() {
            vec![lancement.pj]
        } else {
            lancement.cibles
        },
        resultat_de: lancement.resultat_de,
        echec_arcanique_d100: lancement.echec_arcanique_d100,
        duree: lancement.duree,
        choix_energie: lancement.choix_energie,
        ..Default::default()
    };
    let sortie = match combat::lancer_hors_combat(&params, &|id| contextes.get(&id).cloned()) {
        Ok(s) => s,
        Err(e) => return Retour::erreur(e.to_string()),
    };
    let message = sortie.notes.join(" ");
    let mut evenements: Vec<Evenement> = Vec::new();
    if let Some(fiche) = sortie.fiche {
        evenements.push(Evenement::Fiche {
            pj: IdPersonnage(lancement.pj),
            evenement: fiche,
        });
    }
    evenements.extend(sortie.evenements.into_iter().map(Evenement::Aventure));
    x.executer(
        Evenement::Groupe {
            libelle: "Lancer un sort (hors combat)".into(),
            evenements,
        },
        &message,
    )
}

/// Un sort du catalogue pour la liste déroulante d'un objet magique.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SortCatalogueVue {
    pub nom_en: String,
    pub nom: String,
    /// Niveau de sort le plus bas parmi les classes qui le lancent.
    pub niveau_min: u32,
}

/// Catalogue des sorts (noms anglais, noms français, niveau minimum), trié par nom français.
#[tauri::command]
pub fn catalogue_sorts() -> Vec<SortCatalogueVue> {
    let traductions = fiches::traductions::Traductions::partage();
    let mut sorts: Vec<SortCatalogueVue> = fiches::Referentiel::partage()
        .tous_les_sorts()
        .iter()
        .filter_map(|s| {
            let niveau_min = s.niveaux.values().copied().min()?;
            Some(SortCatalogueVue {
                nom: traductions
                    .sort(&s.nom_en)
                    .map_or_else(|| s.nom_en.clone(), |f| f.nom.clone()),
                nom_en: s.nom_en.clone(),
                niveau_min,
            })
        })
        .collect();
    sorts.sort_by(|a, b| a.nom.cmp(&b.nom));
    sorts
}

/// Forme animale du druide prise hors combat (pouvoir « Utiliser », pas de combat en cours).
#[tauri::command]
pub fn aventure_prendre_forme(s: S, pj: u32, forme: String, creature: String) -> Retour {
    let mut x = session(&s);
    if x.combat.is_some() {
        return Retour::erreur("Un combat est en cours : prendre la forme depuis le combat");
    }
    let Some(etat) = x.avec_etat(|e| e.aventure.clone()).flatten() else {
        return Retour::erreur("Aucune aventure en cours");
    };
    let contextes = x.contextes();
    let evenements =
        match combat::hors_combat::evenements_forme_animale(&etat, pj, &forme, &creature, &|id| {
            contextes.get(&id).cloned()
        }) {
            Ok(e) => e,
            Err(e) => return Retour::erreur(e),
        };
    x.executer(
        Evenement::Groupe {
            libelle: "Forme animale (hors combat)".into(),
            evenements: evenements.into_iter().map(Evenement::Aventure).collect(),
        },
        "Forme animale prise",
    )
}

/// Créature du Bestiaire compatible avec une forme (fiche pour le choix).
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatureForme {
    pub nom: String,
    pub fp: String,
    pub niveau: u32,
    pub type_creature: String,
    pub taille: String,
    pub pv: i32,
    pub ca: i32,
    pub init: i32,
    pub sauvegardes: Vec<(String, i32)>,
    pub caracteristiques: Vec<(String, i32)>,
    pub modificateurs: Vec<(String, i32)>,
    pub vitesse: String,
    pub attaques: String,
    pub lignes: Vec<(String, String)>,
}

#[tauri::command]
pub fn combat_creatures_forme(forme: String) -> Vec<CreatureForme> {
    let r = fiches::Referentiel::partage();
    let Some(f) = r.formes.iter().find(|f| f.id == forme) else {
        return Vec::new();
    };
    combat::invocations::creatures_pour_forme(f)
        .into_iter()
        .map(|c| CreatureForme {
            nom: c.nom.clone(),
            fp: c.fp.clone(),
            niveau: c.niveau,
            type_creature: c.type_creature.clone(),
            taille: c.taille.clone(),
            pv: c.pv,
            ca: c.ca,
            init: c.init,
            sauvegardes: c.sauvegardes.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            caracteristiques: c
                .caracteristiques
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            modificateurs: c
                .caracteristiques
                .iter()
                .map(|(k, v)| (k.clone(), (v - 10).div_euclid(2)))
                .collect(),
            vitesse: c.vitesse.clone(),
            attaques: c.attaques.clone(),
            lignes: c
                .lignes
                .iter()
                .map(|l| (l.libelle.clone(), l.valeur.clone()))
                .collect(),
        })
        .collect()
}
