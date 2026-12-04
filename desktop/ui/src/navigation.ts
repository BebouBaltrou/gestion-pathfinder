// Architecture de la V2 : six « espaces » qui regroupent les pages par usage (et non plus une longue
// liste à gauche). Chaque espace retient sa dernière page ; Alt+1…6 passe d'un espace à l'autre.

import type { Page } from "./App";

export type Espace = {
  id: string;
  nom: string;
  icone: string;
  /** Une phrase : à quoi sert l'espace (page d'accueil, palette). */
  resume: string;
  pages: [Page, string][];
};

export const ESPACES: Espace[] = [
  {
    id: "accueil",
    nom: "Ce soir",
    icone: "accueil",
    resume: "Tout ce qui compte pour la prochaine séance, sur un seul écran.",
    pages: [["accueil", "Ce soir"]],
  },
  {
    id: "table",
    nom: "Table",
    icone: "aventure",
    resume: "L'aventure en cours : horloge, santé, sorts, combat.",
    pages: [
      ["aventure", "Aventure et combat"],
      ["adversaires", "Adversaires"],
      ["magie", "Arbitre de magie"],
    ],
  },
  {
    id: "heros",
    nom: "Héros",
    icone: "personnages",
    resume: "Les personnages, leur équipement, leurs montures et leurs alliés.",
    pages: [
      ["personnages", "Personnages"],
      ["inventaire", "Inventaire"],
      ["biens", "Montures et véhicules"],
      ["organigramme", "Organigramme"],
    ],
  },
  {
    id: "domaines",
    nom: "Domaines",
    icone: "localites",
    resume: "L'intermède : localités, bâtiments, organisations, recettes.",
    pages: [
      ["tableau", "Vue d'ensemble"],
      ["carte", "Carte de Golarion"],
      ["localites", "Localités"],
      ["batiments", "Bâtiments"],
      ["organisations", "Organisations"],
      ["gestionnaires", "Gestionnaires"],
      ["recettes", "Recettes"],
      ["modeles", "Modèles personnels"],
    ],
  },
  {
    id: "chronique",
    nom: "Chronique",
    icone: "notes",
    resume: "La mémoire de la campagne : notes, historique, statistiques.",
    pages: [
      ["notes", "Notes"],
      ["historique", "Historique"],
      ["statistiques", "Statistiques"],
    ],
  },
  {
    id: "bibliotheque",
    nom: "Bibliothèque",
    icone: "referentiel",
    resume: "Les règles du livre et les points encore à trancher.",
    pages: [
      ["referentiel", "Référentiel"],
      ["points", "Points à confirmer"],
    ],
  },
];

/** Pages hors espaces, ouvertes depuis la barre du haut (menu de la campagne, réglages). */
export const PAGES_SYSTEME: [Page, string][] = [
  ["campagnes", "Campagnes"],
  ["parametres", "Paramètres"],
];

export function espaceDe(p: Page): Espace | null {
  return ESPACES.find((e) => e.pages.some(([id]) => id === p)) ?? null;
}

// Disposition : « espaces » (nouvelle) ou « classique » (barre latérale d'origine), au choix.
export type Disposition = "espaces" | "classique";
const CLE_DISPOSITION = "gestion-pathfinder.disposition";

export function dispositionEnregistree(): Disposition {
  try {
    return window.localStorage.getItem(CLE_DISPOSITION) === "classique" ? "classique" : "espaces";
  } catch {
    return "espaces";
  }
}

export function enregistrerDisposition(d: Disposition) {
  try {
    window.localStorage.setItem(CLE_DISPOSITION, d);
  } catch {
    /* choix gardé jusqu'à la fermeture */
  }
  window.dispatchEvent(new CustomEvent(EVENEMENT_DISPOSITION, { detail: d }));
}

export const EVENEMENT_DISPOSITION = "gestion-pathfinder:disposition";
