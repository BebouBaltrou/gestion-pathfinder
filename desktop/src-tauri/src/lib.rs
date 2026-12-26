//! Application (Windows, Linux, Android) : fenêtre native Tauri, interface web locale.
//! Les commandes ci-dessous sont la seule porte entre l'interface et le cœur de règles.

mod aventure;
mod dialogue;
mod export;
mod import_fiche;
mod inventaire;
mod notes;
mod personnages;
mod session;
mod synchro;

use campagne::evenements::Evenement;
use campagne::modele::IdLocalite;
use serde::Serialize;
use session::{FichierCampagne, Retour, Session};
use std::path::Path;
use std::sync::Mutex;
use tauri::State;

pub(crate) struct Etat(Mutex<Session>);

pub(crate) type S<'a> = State<'a, Etat>;

/// Ce que la coquille de l'interface affiche en permanence.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EtatApp {
    entete: Option<vues::Entete>,
    campagnes: Vec<FichierCampagne>,
    dossier: String,
    /// (actions, jours) d'avance de la simulation sur la campagne réelle.
    simulation: Option<(i64, i64)>,
    /// Un combat est en cours (copie de travail) : le reste de la campagne est verrouillé.
    combat_en_cours: bool,
}

pub(crate) fn session<'a>(s: &'a State<'_, Etat>) -> std::sync::MutexGuard<'a, Session> {
    // une commande qui a paniqué ne doit pas bloquer les suivantes
    s.0.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
fn etat_app(s: S) -> EtatApp {
    let mut x = session(&s);
    let simulation = x.ecart_simulation();
    let r = x.r.clone();
    EtatApp {
        entete: x.campagne.as_mut().map(|c| vues::entete(c, &r)),
        campagnes: x.lister(),
        dossier: x.dossier.to_string_lossy().to_string(),
        simulation,
        combat_en_cours: x.combat.is_some(),
    }
}

#[tauri::command]
fn ouvrir_campagne(s: S, chemin: String) -> Retour {
    session(&s).ouvrir(Path::new(&chemin))
}

#[tauri::command]
fn creer_campagne(
    s: S,
    nom: String,
    calendrier: Option<vues::parametres::SaisieCalendrier>,
) -> Retour {
    session(&s).creer(&nom, calendrier.as_ref())
}

#[tauri::command]
fn calendrier_par_defaut() -> vues::parametres::VueCalendrier {
    vues::parametres::calendrier_par_defaut()
}

#[tauri::command]
fn exporter_campagne(s: S) -> Retour {
    export::exporter(&mut session(&s), export::Export::Campagne)
}

#[tauri::command]
fn exporter_recapitulatif(s: S) -> Retour {
    export::exporter(&mut session(&s), export::Export::Recapitulatif)
}

#[tauri::command]
fn exporter_historique(s: S) -> Retour {
    export::exporter(&mut session(&s), export::Export::Historique)
}

#[tauri::command]
fn importer_campagne(s: S) -> Retour {
    export::importer(&mut session(&s))
}

#[tauri::command]
fn ouvrir_dossier(s: S) -> Retour {
    export::ouvrir_dossier(&session(&s))
}

#[tauri::command]
fn tableau_de_bord(s: S) -> Option<vues::tableau::TableauDeBord> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::tableau::tableau_de_bord(c, &r))
}

#[tauri::command]
fn statistiques(s: S) -> Option<vues::statistiques::PageStatistiques> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::statistiques::page_statistiques(c.etat(&r), &r))
}

#[tauri::command]
fn courbes_patrimoine(s: S) -> Option<vues::courbes::CourbesPatrimoine> {
    let x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_ref()
        .map(|c| vues::courbes::courbes_patrimoine(c, &r))
}

// ---------------------------------------------------------------- localités

#[tauri::command]
fn page_localites(s: S) -> Option<vues::localites::PageLocalites> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::localites::page_localites(c, &r))
}

#[tauri::command]
fn categorie_suggeree(s: S, population: String) -> Option<vues::localites::ChoixCategorie> {
    vues::localites::categorie_suggeree(&population, &session(&s).r)
}

#[tauri::command]
fn lire_montant(texte: String) -> Option<vues::Somme> {
    vues::localites::lire_montant(&texte)
}

/// Exécute l'événement construit à partir d'une saisie, ou signale la saisie refusée.
fn executer_saisie(x: &mut Session, ev: Result<Evenement, String>, succes: &str) -> Retour {
    match ev {
        Ok(ev) => x.executer(ev, succes),
        Err(e) => Retour::erreur(e),
    }
}

#[tauri::command]
fn creer_localite(s: S, saisie: vues::localites::SaisieLocalite) -> Retour {
    let mut x = session(&s);
    let Some(id) = x.campagne.as_ref().map(|c| c.nouvel_id_localite()) else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = saisie.creation(id, &x.r);
    executer_saisie(
        &mut x,
        ev,
        &format!("Localité « {} » créée", saisie.nom.trim()),
    )
}

#[tauri::command]
fn modifier_localite(s: S, id: u32, saisie: vues::localites::SaisieLocalite) -> Retour {
    let mut x = session(&s);
    let ev = saisie.modification(IdLocalite(id), &x.r);
    executer_saisie(&mut x, ev, "Localité modifiée")
}

#[tauri::command]
fn avertissement_suppression_localite(s: S, id: u32) -> String {
    let mut x = session(&s);
    let r = x.r.clone();
    match x.campagne.as_mut() {
        Some(c) => vues::localites::avertissement_suppression(c, &r, id),
        None => "Aucune campagne ouverte".into(),
    }
}

#[tauri::command]
fn supprimer_localite(s: S, id: u32) -> Retour {
    session(&s).executer(
        Evenement::LocaliteSupprimee { id: IdLocalite(id) },
        "Localité supprimée (« Annuler » la ramène)",
    )
}

#[tauri::command]
fn supprimer_personnage(s: S, id: u32) -> Retour {
    session(&s).executer(
        Evenement::PersonnageSupprime {
            id: campagne::modele::IdPersonnage(id),
        },
        "Personnage supprimé (« Annuler » le ramène)",
    )
}

#[tauri::command]
fn supprimer_campagne(s: S, chemin: String) -> Retour {
    session(&s).supprimer_campagne(Path::new(&chemin))
}

#[tauri::command]
fn mouvement_po(s: S, injection: bool, pj: u32, localite: u32, montant: String) -> Retour {
    let mut x = session(&s);
    let ev = vues::localites::mouvement_po(injection, pj, localite, &montant);
    let succes = match (&ev, injection) {
        (Ok(Evenement::InjectionPo { montant, .. }), true) => format!("{montant} injectés"),
        (Ok(Evenement::RetraitPo { montant, .. }), false) => format!("{montant} retirés"),
        _ => String::new(),
    };
    executer_saisie(&mut x, ev, &succes)
}

#[tauri::command]
fn transfert(
    s: S,
    de: u32,
    vers: u32,
    ressource: String,
    quantite: String,
    duree: String,
) -> Retour {
    let mut x = session(&s);
    let Some(id) = x.campagne.as_ref().map(|c| c.nouvel_id_transfert()) else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::localites::transfert(id, de, vers, &ressource, &quantite, &duree);
    let succes = match &ev {
        Ok(Evenement::TransfertEnvoye { lot, .. }) => format!("Transfert de {lot} envoyé"),
        _ => String::new(),
    };
    executer_saisie(&mut x, ev, &succes)
}

#[tauri::command]
fn ajustement(
    s: S,
    localite: u32,
    delta_po: String,
    ajout: vues::Capitaux,
    retrait: vues::Capitaux,
    motif: String,
) -> Retour {
    let mut x = session(&s);
    let ev = vues::localites::ajustement(localite, &delta_po, ajout, retrait, &motif);
    executer_saisie(&mut x, ev, "Ajustement enregistré")
}

// ---------------------------------------------------------------- personnages

#[tauri::command]
fn page_personnages(s: S) -> Option<vues::personnages::PagePersonnages> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::personnages::page_personnages(c, &r))
}

#[tauri::command]
fn modifier_personnage(s: S, id: u32, nom: String, prestige: String) -> Retour {
    let mut x = session(&s);
    let ev = vues::personnages::modification(id, &nom, &prestige);
    executer_saisie(&mut x, ev, "Personnage modifié")
}

#[tauri::command]
fn deplacer_personnage(s: S, id: u32, vers: Option<u32>) -> Retour {
    session(&s).executer(
        vues::personnages::deplacement(id, vers),
        "Déplacement enregistré",
    )
}

#[tauri::command]
fn ajuster_compte(s: S, pj: u32, delta: String, motif: String) -> Retour {
    let mut x = session(&s);
    let ev = vues::personnages::ajustement_compte(pj, &delta, &motif);
    executer_saisie(&mut x, ev, "Compte mis à jour")
}

// ---------------------------------------------------------------- bâtiments

/// Passe la fenêtre en plein écran ou en fenêtre ; renvoie le nouvel état.
#[tauri::command]
#[cfg(desktop)]
fn basculer_plein_ecran(fenetre: tauri::Window) -> Result<bool, String> {
    let actif = !fenetre.is_fullscreen().map_err(|e| e.to_string())?;
    fenetre.set_fullscreen(actif).map_err(|e| e.to_string())?;
    Ok(actif)
}

/// Sur Android, l'application occupe déjà tout l'écran.
#[tauri::command]
#[cfg(mobile)]
fn basculer_plein_ecran() -> Result<bool, String> {
    Ok(true)
}

#[tauri::command]
fn organigramme(s: S) -> Option<vues::organigramme::Organigramme> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::organigramme::organigramme(c.etat(&r), "Votre personnage"))
}

#[tauri::command]
fn page_batiments(s: S) -> Option<vues::batiments::PageBatiments> {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    x.campagne
        .as_mut()
        .map(|c| vues::batiments::page_batiments(c, &r, &m))
}

#[tauri::command]
fn apercu_creation_batiment(
    s: S,
    saisie: vues::batiments::SaisieBatiment,
) -> Option<vues::batiments::ApercuCreation> {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    x.campagne
        .as_mut()
        .and_then(|c| vues::batiments::apercu_creation(c, &r, &m, &saisie))
}

/// Exécute un événement construit par le cœur (message de succès compris).
fn executer_construit(x: &mut Session, ev: Result<(Evenement, String), String>) -> Retour {
    match ev {
        Ok((ev, msg)) => x.executer(ev, &msg),
        Err(e) => Retour::erreur(e),
    }
}

#[tauri::command]
fn creer_batiment(s: S, saisie: vues::batiments::SaisieBatiment) -> Retour {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::batiments::creation(c, &r, &m, &saisie);
    executer_construit(&mut x, ev)
}

#[tauri::command]
fn fiche_batiment(s: S, id: u32) -> Option<vues::batiments::FicheBatiment> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .and_then(|c| vues::batiments::fiche_batiment(c, &r, id))
}

#[tauri::command]
fn action_batiment(s: S, action: vues::actions_batiments::ActionBatiment) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::actions_batiments::action(c, &r, action);
    executer_construit(&mut x, ev)
}

#[tauri::command]
fn mise_en_vente(
    s: S,
    cible: vues::ventes::Cible,
    jours: String,
    influence: u32,
    po: String,
) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let etat = c.etat(&r).clone();
    let ev = vues::ventes::mise_en_vente(&etat, &r, cible, &jours, influence, &po);
    executer_construit(&mut x, ev)
}

/// Enregistre un bâtiment comme modèle personnel (un modèle du même nom est remplacé).
#[tauri::command]
fn enregistrer_modele_batiment(s: S, id: u32) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let etat = c.etat(&r).clone();
    let Some(b) = etat.batiments.get(&campagne::modele::IdBatiment(id)) else {
        return Retour::erreur("Bâtiment introuvable");
    };
    let m = campagne::modeles_perso::BatimentPerso::depuis(&etat, b, &b.nom);
    let nom = b.nom.clone();
    x.modeles.ajouter_batiment(m);
    match x.enregistrer_modeles() {
        Ok(()) => Retour::ok(format!("Modèle personnel « {nom} » enregistré")),
        Err(e) => Retour::erreur(e),
    }
}

#[tauri::command]
fn supprimer_modele_batiment(s: S, id: String) -> Retour {
    let mut x = session(&s);
    let Some(nom) = id.strip_prefix(campagne::modeles_perso::PREFIXE) else {
        return Retour::erreur("Ce modèle est officiel : il ne peut pas être supprimé");
    };
    let nom = nom.to_string();
    x.modeles.batiments.retain(|m| m.nom != nom);
    match x.enregistrer_modeles() {
        Ok(()) => Retour::ok(format!("Modèle personnel « {nom} » supprimé")),
        Err(e) => Retour::erreur(e),
    }
}

// ---------------------------------------------------------------- organisations

#[tauri::command]
fn page_organisations(s: S) -> Option<vues::organisations::PageOrganisations> {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    x.campagne
        .as_mut()
        .map(|c| vues::organisations::page_organisations(c, &r, &m))
}

#[tauri::command]
fn apercu_creation_organisation(
    s: S,
    saisie: vues::batiments::SaisieBatiment,
) -> Option<vues::batiments::ApercuCreation> {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    x.campagne
        .as_mut()
        .and_then(|c| vues::organisations::apercu_creation(c, &r, &m, &saisie))
}

#[tauri::command]
fn creer_organisation(s: S, saisie: vues::batiments::SaisieBatiment) -> Retour {
    let mut x = session(&s);
    let (r, m) = (x.r.clone(), x.modeles.clone());
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::organisations::creation(c, &r, &m, &saisie);
    executer_construit(&mut x, ev)
}

#[tauri::command]
fn fiche_organisation(s: S, id: u32) -> Option<vues::organisations::FicheOrganisation> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .and_then(|c| vues::organisations::fiche_organisation(c, &r, id))
}

#[tauri::command]
fn action_organisation(s: S, action: vues::organisations::ActionOrganisation) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::organisations::action(c, &r, action);
    executer_construit(&mut x, ev)
}

#[tauri::command]
fn enregistrer_modele_organisation(s: S, id: u32) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let etat = c.etat(&r).clone();
    let Some(o) = etat
        .organisations
        .get(&campagne::modele::IdOrganisation(id))
    else {
        return Retour::erreur("Organisation introuvable");
    };
    let m = campagne::modeles_perso::OrganisationPerso::depuis(&etat, o, &o.nom);
    let nom = o.nom.clone();
    x.modeles.ajouter_organisation(m);
    match x.enregistrer_modeles() {
        Ok(()) => Retour::ok(format!("Modèle personnel « {nom} » enregistré")),
        Err(e) => Retour::erreur(e),
    }
}

#[tauri::command]
fn supprimer_modele_organisation(s: S, id: String) -> Retour {
    let mut x = session(&s);
    let Some(nom) = id.strip_prefix(campagne::modeles_perso::PREFIXE) else {
        return Retour::erreur("Ce modèle est officiel : il ne peut pas être supprimé");
    };
    let nom = nom.to_string();
    x.modeles.organisations.retain(|m| m.nom != nom);
    match x.enregistrer_modeles() {
        Ok(()) => Retour::ok(format!("Modèle personnel « {nom} » supprimé")),
        Err(e) => Retour::erreur(e),
    }
}

// ---------------------------------------------------------------- gestionnaires

#[tauri::command]
fn page_gestionnaires(s: S) -> Option<vues::gestionnaires::PageGestionnaires> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::gestionnaires::page_gestionnaires(c, &r))
}

#[tauri::command]
fn action_gestionnaire(s: S, action: vues::gestionnaires::ActionGestionnaire) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::gestionnaires::action(c, &r, action);
    executer_construit(&mut x, ev)
}

// ---------------------------------------------------------------- biens (véhicules et montures)

#[tauri::command]
fn page_biens(s: S) -> Option<vues::biens::PageBiens> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne.as_mut().map(|c| vues::biens::page_biens(c, &r))
}

#[tauri::command]
fn action_bien(s: S, action: vues::biens::ActionBien) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::biens::action(c, &r, action);
    executer_construit(&mut x, ev)
}

/// Recrute un partisan du don Prestige, avec une équipe équivalente du livre (facultative).
#[tauri::command]
fn recruter_partisan(
    s: S,
    maitre: u32,
    niveau: u32,
    nom: String,
    equipe_reference: Option<String>,
    note: String,
) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev =
        vues::prestige_don::recruter_partisan(c, &r, maitre, niveau, nom, equipe_reference, note);
    executer_construit(&mut x, ev)
}

// ---------------------------------------------------------------- historique, points, paramètres

#[tauri::command]
fn page_historique(s: S) -> Option<vues::historique::PageHistorique> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::historique::page_historique(c, &r))
}

/// Palette Ctrl+K : sorts, dons et états du Manuel des joueurs (textes et sources du livre).
#[tauri::command]
fn rechercher_regles(requete: String) -> Vec<vues::recherche::ResultatRegle> {
    vues::recherche::rechercher_regles(&requete, 30)
}

/// Fiche (texte du livre) d'un pouvoir de lignage, d'après la source de sa ressource.
#[tauri::command]
fn fiche_pouvoir_lignage(source: String) -> Option<vues::recherche::ResultatRegle> {
    vues::recherche::fiche_pouvoir_lignage(&source)
}

/// Ouvre la carte de Golarion (PathfinderWiki) dans une fenêtre à part de l'application : intégrée
/// dans une page, la carte ne charge pas ses tuiles. Asynchrone : créer une fenêtre dans une commande
/// synchrone bloque sous Windows.
#[tauri::command]
async fn ouvrir_carte(app: tauri::AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://map.pathfinderwiki.com/") {
        return Err("Adresse de carte non reconnue.".into());
    }
    // téléphone : pas de seconde fenêtre, la carte s'ouvre dans le navigateur
    #[cfg(mobile)]
    {
        use tauri_plugin_opener::OpenerExt;
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())
    }
    #[cfg(desktop)]
    {
        let adresse = tauri::Url::parse(&url).map_err(|e| e.to_string())?;
        if let Some(fenetre) = tauri::Manager::get_webview_window(&app, "carte") {
            fenetre.navigate(adresse).map_err(|e| e.to_string())?;
            fenetre.set_focus().map_err(|e| e.to_string())?;
            return Ok(());
        }
        tauri::WebviewWindowBuilder::new(&app, "carte", tauri::WebviewUrl::External(adresse))
            .title("Carte de Golarion — PathfinderWiki")
            .inner_size(1280.0, 860.0)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Demande à l'arbitre de magie (contresort, dissipation, résistance à la magie).
#[derive(serde::Deserialize)]
#[serde(tag = "genre", rename_all = "camelCase")]
enum DemandeMagie {
    Identifier {
        total: i32,
        niveau_sort: u32,
    },
    Dissiper {
        d20: u32,
        nls: u32,
        effets: Vec<(String, u32)>,
    },
    Contrer {
        d20: u32,
        nls: u32,
        nls_adverse: u32,
        supreme: bool,
    },
    Resistance {
        d20: u32,
        nls: u32,
        rm: u32,
    },
}

/// Arbitre de magie : comparaisons du Manuel des joueurs, avec explication et source.
#[tauri::command]
fn arbitre_magie(demande: DemandeMagie) -> vues::magie::ResultatMagie {
    use vues::magie::*;
    match demande {
        DemandeMagie::Identifier { total, niveau_sort } => identifier_sort(total, niveau_sort),
        DemandeMagie::Dissiper { d20, nls, effets } => dissipation_ciblee(d20, nls, &effets),
        DemandeMagie::Contrer {
            d20,
            nls,
            nls_adverse,
            supreme,
        } => contresort_par_dissipation(d20, nls, nls_adverse, supreme),
        DemandeMagie::Resistance { d20, nls, rm } => test_resistance_magie(d20, nls, rm),
    }
}

/// Résumé de séance (Markdown) des opérations entre deux jours de campagne.
#[tauri::command]
fn resume_periode(s: S, du: u32, au: u32) -> Option<String> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::historique::resume_periode(c, &r, du, au))
}

/// Règles en suspens relevées dans les documents de travail (`docs/POINTS_A_CONFIRMER_*.md`).
#[tauri::command]
fn suivi_points() -> vues::suivi_points::SuiviPoints {
    vues::suivi_points::suivi_points()
}

#[tauri::command]
fn page_points(s: S) -> vues::points::PagePoints {
    let x = session(&s);
    let afficher = x
        .campagne
        .as_ref()
        .is_none_or(|c| c.options.afficher_avertissements);
    vues::points::page_points(&x.r, afficher)
}

#[tauri::command]
fn page_referentiel(s: S) -> vues::referentiel::PageReferentiel {
    vues::referentiel::page_referentiel(&session(&s).r)
}

#[tauri::command]
fn page_modeles(s: S) -> vues::modeles::PageModeles {
    vues::modeles::page_modeles(&session(&s).modeles)
}

#[tauri::command]
fn page_parametres(s: S) -> Option<vues::parametres::PageParametres> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::parametres::page_parametres(c, &r))
}

#[tauri::command]
fn regler(s: S, id: String, actif: bool) -> Retour {
    use vues::parametres::ResultatReglage;
    let mut x = session(&s);
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    match vues::parametres::regler(c, &id, actif) {
        Ok(ResultatReglage::Evenement(ev, msg)) => x.executer(*ev, &msg),
        Ok(ResultatReglage::Enregistre(msg)) => match x.enregistrer() {
            Ok(()) => Retour::ok(msg),
            Err(e) => Retour::erreur(e),
        },
        Err(e) => Retour::erreur(e),
    }
}

#[tauri::command]
fn regler_calendrier(
    s: S,
    jour_semaine: u8,
    jour: u8,
    mois: u8,
    annee: i32,
    bissextile: String,
) -> Retour {
    let mut x = session(&s);
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    match vues::parametres::regler_calendrier(c, jour_semaine, jour, mois, annee, &bissextile) {
        Ok(()) => match x.enregistrer() {
            Ok(()) => Retour::ok("Calendrier enregistré"),
            Err(e) => Retour::erreur(e),
        },
        Err(e) => Retour::erreur(e),
    }
}

// ---------------------------------------------------------------- recettes

#[tauri::command]
fn vue_recettes(
    s: S,
    entree: vues::recettes::EntreeRecettes,
) -> Option<vues::recettes::VueRecettes> {
    let mut x = session(&s);
    let r = x.r.clone();
    x.campagne
        .as_mut()
        .map(|c| vues::recettes::vue_recettes(c, &r, &entree))
}

#[tauri::command]
fn encaisser_recettes(s: S, entree: vues::recettes::EntreeRecettes) -> Retour {
    let mut x = session(&s);
    let r = x.r.clone();
    let Some(c) = x.campagne.as_mut() else {
        return Retour::erreur("Aucune campagne ouverte");
    };
    let ev = vues::recettes::encaisser(c, &r, &entree);
    executer_construit(&mut x, ev)
}

// ---------------------------------------------------------------- temps

#[tauri::command]
fn avancer(s: S, jours: u32) -> Retour {
    let succes = if jours == 1 {
        "Jour suivant".to_string()
    } else {
        format!("{jours} jours écoulés")
    };
    session(&s).executer(Evenement::JoursAvances { nombre: jours }, &succes)
}

#[tauri::command]
fn annuler(s: S) -> Retour {
    session(&s).annuler()
}

#[tauri::command]
fn retablir(s: S) -> Retour {
    session(&s).retablir()
}

#[tauri::command]
fn resoudre_prestige(s: S, localite: u32, reussi: bool) -> Retour {
    session(&s).executer(
        Evenement::TestPrestigeResolu {
            localite: IdLocalite(localite),
            reussi,
        },
        if reussi {
            "Test de prestige réussi"
        } else {
            "Test de prestige raté : voyez avec le MJ ce qu'il advient des entreprises"
        },
    )
}

#[tauri::command]
fn simulation(s: S, action: String) -> Retour {
    let mut x = session(&s);
    match action.as_str() {
        "demarrer" => x.demarrer_simulation(),
        "abandonner" => x.abandonner_simulation(),
        "garder" => x.garder_simulation(),
        _ => Retour::erreur("action de simulation inconnue"),
    }
}

/// Essai automatique de bout en bout (compilation sur GitHub) : l'interface enchaîne
/// quelques actions puis écrit son rapport dans le fichier indiqué et ferme l'application.
fn fichier_autotest() -> Option<String> {
    std::env::var("GESTION_PATHFINDER_AUTOTEST").ok()
}

#[tauri::command]
fn autotest_actif() -> bool {
    fichier_autotest().is_some()
}

#[tauri::command]
fn autotest_fin(app: tauri::AppHandle, rapport: String) {
    if let Some(f) = fichier_autotest() {
        let _ = std::fs::write(f, rapport);
        app.exit(0);
    }
}

// ---------------------------------------------------------------- synchronisation PC / téléphone

/// Serveur ouvert sur le PC pendant qu'une synchronisation est en cours.
#[derive(Default)]
struct Liaison(Mutex<Option<synchro::Serveur>>);

fn verrou_synchro(x: &Session) -> Result<(), String> {
    if x.combat.is_some() || x.simulation.is_some() {
        return Err("Terminez le combat ou la simulation avant de synchroniser".into());
    }
    Ok(())
}

/// Recharge ce que la synchronisation vient de remplacer.
fn recharger(x: &mut Session, ecrits: &[String]) {
    x.modeles = campagne::modeles_perso::ModelesPerso::charger(&x.dossier);
    let ouverte = x.chemin.clone().filter(|c| {
        c.file_name()
            .is_some_and(|n| ecrits.iter().any(|e| n == e.as_str()))
    });
    let cible = ouverte.or_else(|| match x.chemin {
        Some(_) => None,
        None => x.lister().first().map(|c| c.chemin.clone().into()),
    });
    if let Some(c) = cible {
        let _ = x.ouvrir(&c);
    }
}

#[tauri::command]
fn qr_svg(texte: String) -> Result<String, String> {
    let code = qrcode::QrCode::new(texte.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(260, 260)
        .build())
}

#[tauri::command]
fn synchro_demarrer(app: tauri::AppHandle, s: S, l: State<Liaison>) -> Result<String, String> {
    use tauri::Manager;
    let dossier = {
        let x = session(&s);
        verrou_synchro(&x)?;
        x.dossier.clone()
    };
    let serveur = synchro::demarrer(
        dossier,
        Box::new(move |liste| {
            let etat = app.state::<Etat>();
            let mut x = session(&etat);
            verrou_synchro(&x)?;
            let ecrits = synchro::ecrire(&x.dossier, liste)?;
            recharger(&mut x, &ecrits);
            Ok(ecrits)
        }),
    )?;
    let code = serveur.code.clone();
    *l.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(serveur);
    Ok(code)
}

#[tauri::command]
fn synchro_etat(l: State<Liaison>) -> Option<String> {
    let l = l.0.lock().unwrap_or_else(|e| e.into_inner());
    l.as_ref()
        .map(|x| x.message.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

#[tauri::command]
fn synchro_arreter(l: State<Liaison>) {
    *l.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[tauri::command(async)]
fn synchro_preparer(s: S, code: String) -> Result<Vec<synchro::Ligne>, String> {
    let dossier = session(&s).dossier.clone();
    synchro::preparer(&dossier, &code)
}

#[tauri::command(async)]
fn synchro_appliquer(
    s: S,
    code: String,
    choix: std::collections::BTreeMap<String, String>,
) -> Retour {
    let mut x = session(&s);
    let ecrits: Vec<String> = x
        .chemin
        .iter()
        .filter_map(|c| c.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .collect();
    let resultat = verrou_synchro(&x).and_then(|()| synchro::appliquer(&x.dossier, &code, &choix));
    match resultat {
        Ok((recus, envoyes)) => {
            recharger(&mut x, &ecrits);
            Retour::ok(format!(
                "Synchronisation terminée : {recus} fichier(s) reçu(s), {envoyes} envoyé(s) au PC"
            ))
        }
        Err(e) => Retour::erreur(e),
    }
}

/// Point d'entrée commun : `main.rs` sur ordinateur, l'application Android sur mobile.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    // mise à jour automatique : seulement sur ordinateur (sur Android, on installe le nouvel APK)
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());
    builder
        .manage(Liaison::default())
        .manage(Etat(Mutex::new(Session::demarrer())))
        .setup(|_app| {
            // Android : les campagnes vont dans le dossier privé de l'application.
            #[cfg(mobile)]
            {
                use tauri::Manager;
                if let Ok(d) = _app.path().app_data_dir() {
                    std::env::set_var("GESTION_PATHFINDER_DOSSIER", d.join("campagnes"));
                    let etat = _app.state::<Etat>();
                    *etat.0.lock().unwrap_or_else(|e| e.into_inner()) = Session::demarrer();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            etat_app,
            qr_svg,
            synchro_demarrer,
            synchro_etat,
            synchro_arreter,
            synchro_preparer,
            synchro_appliquer,
            ouvrir_campagne,
            creer_campagne,
            calendrier_par_defaut,
            exporter_campagne,
            exporter_recapitulatif,
            exporter_historique,
            importer_campagne,
            ouvrir_dossier,
            tableau_de_bord,
            statistiques,
            courbes_patrimoine,
            page_localites,
            categorie_suggeree,
            lire_montant,
            creer_localite,
            modifier_localite,
            avertissement_suppression_localite,
            supprimer_localite,
            supprimer_personnage,
            supprimer_campagne,
            mouvement_po,
            transfert,
            ajustement,
            page_personnages,
            modifier_personnage,
            deplacer_personnage,
            ajuster_compte,
            page_batiments,
            organigramme,
            basculer_plein_ecran,
            apercu_creation_batiment,
            creer_batiment,
            fiche_batiment,
            action_batiment,
            mise_en_vente,
            enregistrer_modele_batiment,
            supprimer_modele_batiment,
            page_organisations,
            apercu_creation_organisation,
            creer_organisation,
            fiche_organisation,
            action_organisation,
            enregistrer_modele_organisation,
            supprimer_modele_organisation,
            page_gestionnaires,
            action_gestionnaire,
            page_biens,
            action_bien,
            recruter_partisan,
            page_historique,
            page_points,
            rechercher_regles,
            fiche_pouvoir_lignage,
            suivi_points,
            resume_periode,
            arbitre_magie,
            ouvrir_carte,
            page_referentiel,
            page_parametres,
            page_modeles,
            regler,
            regler_calendrier,
            vue_recettes,
            encaisser_recettes,
            avancer,
            annuler,
            retablir,
            resoudre_prestige,
            simulation,
            aventure::aventure_vue,
            aventure::aventure_demarrer,
            aventure::aventure_terminer,
            aventure::aventure_evenement,
            aventure::aventure_utiliser_objet,
            aventure::aventure_recharger_baton,
            aventure::aventure_lancer_sort,
            aventure::catalogue_sorts,
            aventure::aventure_actualiser_ressources,
            aventure::aventure_apercu_recul,
            aventure::combat_vue,
            aventure::combat_demarrer,
            aventure::combat_action,
            aventure::combat_annuler,
            aventure::combat_retablir,
            aventure::combat_apercu_sort,
            aventure::combat_apercu_fin,
            aventure::combat_convocations,
            aventure::combat_formes,
            aventure::combat_formes_animales,
            aventure::aventure_prendre_forme,
            aventure::combat_creatures_forme,
            aventure::combat_terminer,
            aventure::catalogue_actions,
            aventure::catalogue_fp,
            aventure::catalogue_regles,
            aventure::combat_xp,
            aventure::combat_historique,
            aventure::combat_exporter,
            aventure::catalogue_etats,
            notes::page_notes,
            notes::liste_notes,
            notes::chronologie,
            notes::creer_note,
            notes::modifier_note,
            notes::epingler_note,
            notes::supprimer_note,
            notes::noter_objet,
            notes::exporter_notes,
            inventaire::page_inventaire,
            inventaire::catalogue_objets,
            inventaire::types_objets,
            inventaire::inventaire_commande,
            inventaire::vendre_objet_inventaire,
            inventaire::creer_inventaire_personnage,
            inventaire::ajouter_objet_catalogue,
            inventaire::ajouter_conteneur,
            inventaire::ajouter_objet_libre,
            personnages::liste_personnages,
            personnages::fiche_personnage,
            personnages::catalogue_creation,
            personnages::apercu_fiche,
            personnages::creer_personnage,
            personnages::creer_fiche,
            import_fiche::choisir_fiche_pdf,
            import_fiche::importer_fiche_pdf,
            personnages::accorder_niveau_de_depart,
            personnages::prestige_don,
            personnages::prestige_evenement,
            personnages::recruter_acolyte,
            personnages::evenement_fiche,
            personnages::apercu_montee,
            personnages::classes_prestige,
            personnages::essai_montee,
            personnages::regles_campagne,
            personnages::changer_regle,
            autotest_actif,
            autotest_fin
        ])
        .run(tauri::generate_context!())
        .expect("impossible de lancer l'application");
}
