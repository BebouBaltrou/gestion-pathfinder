// Données de la carte de Golarion. La carte est un DESSIN ORIGINAL schématique (aucune image de Paizo) :
// les positions sont approximatives. Les textes de lieux sont des repères à vérifier (statut « à confirmer »).

export type LieuCarte = {
  nom: string;
  region: string;
  /** Position sur la carte de la région (0-1000 × 0-600). */
  x: number;
  y: number;
  resume: string;
};

export type RegionCarte = {
  id: string;
  nom: string;
  continent: string;
  /** Position sur la carte du monde (0-1000 × 0-600). */
  x: number;
  y: number;
  resume: string;
  disponible: boolean;
};

export const REGIONS: RegionCarte[] = [
  { id: "varisie", nom: "Varisie", continent: "Avistan", x: 215, y: 150, resume: "Terres sauvages de l'ouest d'Avistan : Côte perdue, golfe de Varisie, plateau de Storval.", disponible: true },
  { id: "cheliax", nom: "Chéliax", continent: "Avistan", x: 300, y: 235, resume: "Empire infernal du sud-ouest d'Avistan.", disponible: false },
  { id: "absalom", nom: "Absalom", continent: "Mer Intérieure", x: 480, y: 330, resume: "La Cité au centre du monde, sur l'île d'Kortos.", disponible: false },
  { id: "osirion", nom: "Osirion", continent: "Garund", x: 560, y: 395, resume: "Terre des pharaons, au nord-est de Garund.", disponible: false },
];

export const LIEUX: LieuCarte[] = [
  { nom: "Sandpoint", region: "varisie", x: 250, y: 120, resume: "Bourgade côtière de la Côte perdue, port de pêche au nord-ouest de la Varisie." },
  { nom: "Magnimar", region: "varisie", x: 330, y: 400, resume: "« Cité des monuments », sur le golfe de Varisie, dans le sud-ouest de la région." },
  { nom: "Korvosa", region: "varisie", x: 720, y: 360, resume: "Grande cité de l'est de la Varisie, sur la baie des Conquérants, d'origine chélaxienne." },
  { nom: "Riddleport", region: "varisie", x: 520, y: 470, resume: "Cité portuaire turbulente, réputée pour ses pirates et ses contrebandiers." },
  { nom: "Kaer Maga", region: "varisie", x: 560, y: 230, resume: "Cité-forteresse du plateau de Storval, refuge des marginaux." },
];

export const nettoyer = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().trim();
