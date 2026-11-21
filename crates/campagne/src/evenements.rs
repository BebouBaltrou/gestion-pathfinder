//! Événements du journal. Chaque modification de la campagne est un événement immuable ;
//! l'état est recalculé en rejouant le journal (annuler/rétablir, audit).

use crate::modele::*;
use domaine::{CoutCapitaux, Montant};

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Evenement {
    PersonnageCree {
        id: IdPersonnage,
        nom: String,
        compte_initial: Montant,
        prestige: Option<i32>,
    },
    /// Modificateurs du score de Prestige du don (identifiant → nombre de fois).
    PrestigeDonRegle {
        pj: IdPersonnage,
        modificateurs: std::collections::BTreeMap<String, u32>,
    },
    /// `acolyte` devient l'acolyte de `maitre` (don Prestige) ; sa fiche se crée ensuite.
    AcolyteLie {
        acolyte: IdPersonnage,
        maitre: IdPersonnage,
    },
    AcolyteDelie {
        acolyte: IdPersonnage,
    },
    PartisanAjoute {
        maitre: IdPersonnage,
        niveau: u32,
        nom: String,
        /// Équipe qui représente le partisan (créée juste avant, dans le même groupe).
        #[cfg_attr(feature = "serde", serde(default))]
        equipe: Option<IdEquipe>,
        #[cfg_attr(feature = "serde", serde(default))]
        note: String,
    },
    PartisanNote {
        maitre: IdPersonnage,
        index: usize,
        note: String,
    },
    PartisanRetire {
        maitre: IdPersonnage,
        index: usize,
    },
    PersonnageModifie {
        id: IdPersonnage,
        nom: String,
        prestige: Option<i32>,
    },
    /// Le PJ change de localité (ou quitte toute localité : `None`).
    PersonnageDeplace {
        id: IdPersonnage,
        vers: Option<IdLocalite>,
    },
    /// Opération sur l'inventaire (objets, conteneurs, transferts).
    Inventaire(inventaire::Commande),
    /// Notes de la partie : feuille de session, journal de campagne, notes de MJ.
    Notes(notes::Commande),
    LocaliteCreee {
        id: IdLocalite,
        nom: String,
        genre: String,
        population: Option<u32>,
        categorie: CategorieLocalite,
        notes: String,
    },
    LocaliteModifiee {
        id: IdLocalite,
        nom: String,
        genre: String,
        population: Option<u32>,
        categorie: CategorieLocalite,
        notes: String,
    },
    /// Supprime la localité avec ses bâtiments, organisations, équipes et gestionnaires ;
    /// les personnages présents sont conservés, sans localité.
    LocaliteSupprimee {
        id: IdLocalite,
    },
    /// Supprime le personnage, sa fiche et ses liens (acolyte, don Prestige).
    PersonnageSupprime {
        id: IdPersonnage,
    },
    /// Compte du PJ → trésorerie de la localité.
    InjectionPo {
        pj: IdPersonnage,
        localite: IdLocalite,
        montant: Montant,
    },
    /// Trésorerie de la localité → compte du PJ.
    RetraitPo {
        localite: IdLocalite,
        pj: IdPersonnage,
        montant: Montant,
    },
    /// Gain ou dépense du PJ hors de l'application (butin, achats…).
    AjustementCompte {
        pj: IdPersonnage,
        delta: Montant,
        motif: String,
    },
    /// Correction manuelle des soldes d'une localité (récompense du MJ, erreur de saisie…).
    AjustementLocalite {
        localite: IdLocalite,
        delta_po: Montant,
        /// Ajouts de capitaux.
        ajout: CoutCapitaux,
        /// Retraits de capitaux.
        retrait: CoutCapitaux,
        motif: String,
    },
    TransfertEnvoye {
        id: IdTransfert,
        de: IdLocalite,
        vers: IdLocalite,
        lot: Lot,
        duree_jours: u32,
    },
    JoursAvances {
        nombre: u32,
    },
    // ---- bâtiments ----
    BatimentCree {
        id: IdBatiment,
        localite: IdLocalite,
        nom: String,
        classement: String,
        notes: String,
        etages_successifs: bool,
        modele: Option<String>,
    },
    BatimentModifie {
        id: IdBatiment,
        nom: String,
        classement: String,
        notes: String,
        etages_successifs: bool,
    },
    /// Met un bâtiment en favori, ou le retire des favoris (il passe alors en tête sur sa localité).
    BatimentFavori {
        id: IdBatiment,
        favori: bool,
    },
    /// Désigne le personnage propriétaire d'un bâtiment, ou l'enlève (`None`).
    BatimentProprietaire {
        id: IdBatiment,
        proprietaire: Option<IdPersonnage>,
    },
    EtageAjoute {
        batiment: IdBatiment,
        id: IdEtage,
        nom: String,
        mode: ModeChantier,
    },
    EtageModifie {
        batiment: IdBatiment,
        id: IdEtage,
        nom: String,
        mode: ModeChantier,
    },
    /// Ajoute une salle à un étage, à construire ou déjà construite.
    SalleAjoutee {
        id: IdSalle,
        batiment: IdBatiment,
        etage: IdEtage,
        reference: String,
        nom: Option<String>,
        deja_construite: bool,
    },
    SalleModifiee {
        id: IdSalle,
        etage: IdEtage,
        nom: Option<String>,
        ressources: Vec<domaine::Ressource>,
        revenus_actifs: bool,
        brisee: bool,
    },
    SalleRetiree {
        id: IdSalle,
    },
    /// Ajoute une extension à une salle (GC p. 108), à construire ou déjà faite. Pour le piège
    /// (coût « comme une salle piégée », sans valeur fixe), coût, prix et durée sont saisis.
    ExtensionAjoutee {
        salle: IdSalle,
        reference: String,
        deja_construite: bool,
        cout: Option<CoutCapitaux>,
        prix_po: Option<u32>,
        duree: Option<u32>,
    },
    /// Lance la construction d'une extension prévue (accélération en Travail).
    ExtensionLancee {
        salle: IdSalle,
        reference: String,
        facteur: u32,
    },
    /// Extension achetée terminée (prix saisi, par défaut celui du livre).
    ExtensionAchetee {
        salle: IdSalle,
        reference: String,
        payeur: Option<Payeur>,
        prix: Option<Montant>,
    },
    /// Retire une extension encore à construire (une extension faite est permanente).
    ExtensionRetiree {
        salle: IdSalle,
        reference: String,
    },
    /// Lance la construction (facteur 1 à 4 : accélération en Travail, GC p. 95).
    ConstructionLancee {
        salle: IdSalle,
        facteur: u32,
    },
    /// Achète la salle terminée. `prix` : prix saisi (par défaut le prix imprimé) ;
    /// `payeur` : par défaut la trésorerie de la localité du bâtiment.
    SalleAchetee {
        salle: IdSalle,
        #[cfg_attr(feature = "serde", serde(default))]
        payeur: Option<Payeur>,
        #[cfg_attr(feature = "serde", serde(default))]
        prix: Option<Montant>,
    },
    /// Paiement en po (ex. bâtiment acheté directement, prix saisi par le joueur).
    Paiement {
        payeur: Payeur,
        montant: Montant,
        motif: String,
    },
    /// Achat de capitaux à leur valeur d'achat (Table 2-1, GC p. 78), versés dans les
    /// réserves de la localité.
    CapitauxAchetes {
        localite: IdLocalite,
        payeur: Payeur,
        capitaux: CoutCapitaux,
    },
    AmeliorationLancee {
        salle: IdSalle,
        vers: String,
        facteur: u32,
    },
    /// Plusieurs événements appliqués d'un bloc (ex. bâtiment créé depuis un modèle).
    Groupe {
        libelle: String,
        evenements: Vec<Evenement>,
    },
    // ---- organisations, équipes, gestionnaires ----
    OrganisationCreee {
        id: IdOrganisation,
        localite: IdLocalite,
        nom: String,
        classement: String,
        notes: String,
        modele: Option<String>,
    },
    OrganisationModifiee {
        id: IdOrganisation,
        nom: String,
        classement: String,
        notes: String,
    },
    /// Ajoute une équipe à une organisation, dans la localité de l'organisation.
    EquipeAjoutee {
        id: IdEquipe,
        organisation: IdOrganisation,
        reference: String,
        nom: Option<String>,
        lieu: Option<IdBatiment>,
        deja_recrutee: bool,
    },
    EquipeModifiee {
        id: IdEquipe,
        nom: Option<String>,
        ressources: Vec<domaine::Ressource>,
        revenus_actifs: bool,
    },
    /// Change l'appartenance et/ou le lieu de travail d'une équipe (même localité).
    EquipeAffectee {
        id: IdEquipe,
        organisation: IdOrganisation,
        lieu: Option<IdBatiment>,
    },
    EquipeRetiree {
        id: IdEquipe,
    },
    /// Lance le recrutement (facteur 1 à 4 : accélération en Influence, GC p. 95).
    RecrutementLance {
        equipe: IdEquipe,
        facteur: u32,
    },
    /// Équipe acquise d'un coup : prix saisi (par défaut le prix imprimé), payeur au choix.
    EquipeAchetee {
        equipe: IdEquipe,
        payeur: Option<Payeur>,
        prix: Option<Montant>,
    },
    AmeliorationEquipeLancee {
        equipe: IdEquipe,
        vers: String,
        facteur: u32,
    },
    /// Délocalisation (GC p. 95) : prix payé (la moitié du prix de recrutement selon le livre),
    /// jours de préparation (1d6 par groupe, jet saisi) et de voyage (choisis par le joueur).
    DelocalisationLancee {
        equipe: IdEquipe,
        vers: IdLocalite,
        preparation: u32,
        voyage: u32,
        payeur: Payeur,
        prix: Montant,
    },
    GestionnaireEmbauche {
        id: IdGestionnaire,
        reference: Option<String>,
        nom: String,
        salaire: Montant,
        localite: IdLocalite,
    },
    GestionnaireModifie {
        id: IdGestionnaire,
        nom: String,
        salaire: Montant,
        localite: IdLocalite,
        affectations: Vec<Affectation>,
        actif: bool,
    },
    GestionnaireRenvoye {
        id: IdGestionnaire,
    },
    /// Achat d'un véhicule du Manuel ; `payeur` paie `prix`.
    VehiculeAchete {
        id: IdVehicule,
        modele: String,
        nom: String,
        proprietaire: crate::biens::ProprietaireBien,
        payeur: Payeur,
        prix: Montant,
    },
    /// Nom, propriétaire, équipes et gestionnaires d'un véhicule.
    VehiculeModifie {
        id: IdVehicule,
        nom: String,
        proprietaire: crate::biens::ProprietaireBien,
        equipes: Vec<IdEquipe>,
        gestionnaires: Vec<IdGestionnaire>,
    },
    VehiculeRetire {
        id: IdVehicule,
    },
    /// Achat d'une monture ; `payeur` paie `prix`.
    MontureAchetee {
        id: IdMonture,
        modele: String,
        nom: String,
        /// Absent dans les anciennes sauvegardes : déduit de qui la détient.
        #[cfg_attr(feature = "serde", serde(default))]
        proprietaire: Option<crate::biens::ProprietaireBien>,
        detenteur: Option<crate::biens::DetenteurMonture>,
        payeur: Payeur,
        prix: Montant,
    },
    MontureModifiee {
        id: IdMonture,
        nom: String,
        /// Absent : le propriétaire ne change pas.
        #[cfg_attr(feature = "serde", serde(default))]
        proprietaire: Option<crate::biens::ProprietaireBien>,
        detenteur: Option<crate::biens::DetenteurMonture>,
    },
    MontureRetiree {
        id: IdMonture,
    },
    /// Installation d'une amélioration de bateau (données hors Manuel) ; `payeur` paie `prix`.
    VehiculeAmelioree {
        id: IdVehicule,
        amelioration: String,
        quantite: u32,
        payeur: Payeur,
        prix: Montant,
    },
    VehiculeAmeliorationRetiree {
        id: IdVehicule,
        index: usize,
    },
    /// Nombre de passagers à bord (suivi).
    VehiculePassagers {
        id: IdVehicule,
        nombre: u32,
    },
    /// Équipement d'une barde (armure de monture) ; `armure` est le nom anglais du catalogue.
    MontureBardee {
        id: IdMonture,
        armure: String,
        payeur: Payeur,
        prix: Montant,
        /// Barde sortie de l'inventaire : rien n'est débité, `prix` reste son prix pour une revente.
        #[cfg_attr(feature = "serde", serde(default))]
        gratuite: bool,
    },
    MontureDebardee {
        id: IdMonture,
    },
    /// Vente de la barde portée : `beneficiaire` reçoit `prix` (la moitié du prix, GC/Manuel p. 159).
    MontureBardeVendue {
        id: IdMonture,
        beneficiaire: Payeur,
        prix: Montant,
    },
    /// Vente d'un objet de l'inventaire : `beneficiaire` reçoit `prix`. L'objet sort de
    /// l'inventaire par un événement d'inventaire joint dans le même groupe.
    ObjetInventaireVendu {
        id: inventaire::Id,
        beneficiaire: Payeur,
        prix: Montant,
    },
    /// Réglage du salaire d'un gestionnaire affecté à plusieurs établissements :
    /// `false` = payé une fois par jour (défaut, PC-06), `true` = une fois par affectation.
    ReglageSalaireGestionnaire {
        par_affectation: bool,
    },
    /// Phase des recettes d'une localité (GC p. 84 et 94) sur `jours` jours se terminant
    /// aujourd'hui : un test par jour et par ressource, avec les affectations des unités.
    /// `conserves` : capitaux produits que le joueur garde (au plus ce que donnent les tests),
    /// payés au Coût produit (Table 2-1, GC p. 78) par `payeur` (défaut : la localité).
    RecettesPercues {
        localite: IdLocalite,
        jours: u32,
        affectations: Vec<(CleUnite, Vec<(domaine::Ressource, u32)>)>,
        /// Pour chaque ressource testée : un jet par jour (`None` = faire 10).
        jets: Vec<(domaine::Ressource, Vec<JetJour>)>,
        conserves: CoutCapitaux,
        payeur: Option<Payeur>,
        regles: ReglesTest,
    },
    /// Réglage personnalisé : aucune usure des capitaux ni des entreprises dans une localité
    /// qui a un gestionnaire payé.
    ReglageUsure {
        sans_usure_avec_gestionnaire: bool,
    },
    /// Test de prestige au retour après une longue absence (GC p. 82) : résultat noté.
    TestPrestigeResolu {
        localite: IdLocalite,
        reussi: bool,
    },
    /// Abandon d'un bien sans compensation (GC p. 84) : immédiat et définitif.
    AbandonActif {
        cible: Actif,
    },
    /// Mise en vente (GC p. 84) : acheteur trouvé au bout de `jours` (3d6 dans 75 % des cas,
    /// −1d6 par point d'Influence dépensé : jets saisis par le joueur) ; le produit (po et/ou
    /// capitaux, par défaut la moitié du prix ou du coût) arrive à ce moment-là.
    VenteLancee {
        cible: Actif,
        jours: u32,
        influence: u32,
        po: Montant,
        capitaux: CoutCapitaux,
    },
    VenteAnnulee {
        cible: Actif,
    },
    /// Réparation d'une salle brisée (GC p. 92) : po et/ou capitaux (réserves de la localité),
    /// en règle générale la moitié du prix de construction.
    SalleReparee {
        salle: IdSalle,
        payeur: Option<Payeur>,
        po: Montant,
        capitaux: CoutCapitaux,
    },
    /// Réglage de la limite des dépenses (PC-14) : `false` = une limite par localité (défaut),
    /// `true` = une limite par PJ présent, additionnées. Journalisé pour que le changement
    /// ne s'applique qu'à partir de ce jour et reste annulable.
    ReglageLimiteDepense {
        par_pj: bool,
    },
    /// Événement du journal de la fiche d'un PJ (création, XP, montée de niveau, équipement…).
    Fiche {
        pj: IdPersonnage,
        evenement: fiches::journal::EvenementFiche,
    },
    /// Réglages de campagne des personnages (vitesse de progression, points de vie…).
    ReglagePersonnages {
        regles: crate::personnages::ReglesPersonnages,
    },
    /// Le joueur démarre le mode aventure : l'horloge de campagne part du jour courant à
    /// `heure`:`minute`.
    AventureDemarree {
        heure: u32,
        minute: u32,
        /// Suivre la faim et la soif (règle activable).
        survie: bool,
        /// Règle optionnelle des dégâts massifs.
        degats_massifs: bool,
    },
    /// Événement du mode aventure (temps, santé, effets, repos, objets, ressources…). Les
    /// événements à envoyer aux fiches et les minuits franchis sont répercutés automatiquement.
    Aventure(aventure::EvenementAventure),
    /// Un combat est validé : état d'aventure obtenu, événements à répercuter sur les fiches
    /// et minuits franchis (résumé du combat, qui lui vit dans un fichier à part).
    CombatValide {
        aventure: Box<aventure::EtatAventure>,
        fiche: Vec<(aventure::IdPj, fiches::journal::EvenementFiche)>,
        minuits: i64,
        /// Récapitulatif lisible du combat, pour l'historique.
        resume: String,
        /// Rounds achevés.
        #[cfg_attr(feature = "serde", serde(default))]
        rounds: u32,
        /// Bilan par personnage (statistiques de campagne).
        #[cfg_attr(feature = "serde", serde(default))]
        bilan: Vec<BilanCombatPj>,
        /// Journal du combat (round, texte), pour l'historique et l'export.
        #[cfg_attr(feature = "serde", serde(default))]
        journal: Vec<(u32, String)>,
        /// Actions du combat avec les dés saisis, en JSON : le combat peut être rejoué.
        #[cfg_attr(feature = "serde", serde(default))]
        actions: String,
    },
    AventureTerminee,
    Note {
        texte: String,
    },
}

/// Ce qu'un personnage a vécu pendant un combat validé.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BilanCombatPj {
    pub pj: u32,
    pub pv_avant: i32,
    pub pv_apres: i32,
    pub degats_subis: i32,
    pub soins_recus: i32,
    /// Dégâts infligés, saisis à la main.
    pub degats_infliges: i32,
    pub sorts_lances: u32,
    pub objets_utilises: u32,
}

impl Evenement {
    /// Cet événement valide-t-il un combat (seul événement permis tant qu'un combat est en cours) ?
    pub fn valide_un_combat(&self) -> bool {
        match self {
            Evenement::CombatValide { .. } => true,
            Evenement::Groupe { evenements, .. } => {
                evenements.iter().any(Evenement::valide_un_combat)
            }
            _ => false,
        }
    }

    /// Prendre une note reste permis pendant un combat.
    pub fn est_une_note(&self) -> bool {
        matches!(self, Evenement::Notes(_))
    }

    /// Le mode aventure ou combat intervient-il dans cet événement ? (Détermine le format de fichier.)
    pub fn utilise_aventure(&self) -> bool {
        match self {
            Evenement::AventureDemarree { .. }
            | Evenement::Aventure(_)
            | Evenement::CombatValide { .. }
            | Evenement::AventureTerminee => true,
            Evenement::Groupe { evenements, .. } => {
                evenements.iter().any(Evenement::utilise_aventure)
            }
            _ => false,
        }
    }
}

/// Entrée du journal : numéro d'ordre et jour de jeu où l'événement a eu lieu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Entree {
    pub numero: u64,
    pub jour: u32,
    pub evenement: Evenement,
}
