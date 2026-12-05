export const nettoyer = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().trim();

/** Carte officielle de PathfinderWiki (usage non commercial, voir la mention affichée dans la page Carte). */
export const URL_CARTE = "https://map.pathfinderwiki.com/";
export const urlCarte = (zoom: number, lat: number, lng: number) => `${URL_CARTE}#location=${zoom}/${lat}/${lng}`;

/** Les trois niveaux de zoom de la carte. */
export const NIVEAUX = [
  { id: "monde", nom: "Monde", zoom: 0.58 },
  { id: "region", nom: "Région", zoom: 5.5 },
  { id: "ville", nom: "Ville", zoom: 9.5 },
] as const;
export type NiveauId = (typeof NIVEAUX)[number]["id"];
