// Icônes au trait (24 × 24), dessinées pour l'application.

import type { ReactElement, ReactNode } from "react";
import type { Page } from "./App";

type P = { taille?: number };

function Icone({ taille = 18, children }: P & { children: ReactNode }) {
  return (
    <svg
      width={taille}
      height={taille}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

// le menu dessine une icône par page : la vérification TypeScript échoue s'il en manque une
const dessins = {
  aventure: (p) => (
    <Icone {...p}>
      <path d="M14.5 3.5 20.5 3.5 20.5 9.5 11 19" />
      <path d="M9.5 14.5 5 19 3.5 20.5" />
      <path d="M3.5 3.5 9.5 3.5 20.5 14.5" />
      <path d="M13 19 15 21" />
    </Icone>
  ),
  statistiques: (p) => (
    <Icone {...p}>
      <path d="M4 20V11" />
      <path d="M10 20V5" />
      <path d="M16 20v-7" />
      <path d="M22 20H2" />
    </Icone>
  ),
  tableau: (p) => (
    <Icone {...p}>
      <rect x="3" y="3" width="7" height="9" rx="1.5" />
      <rect x="14" y="3" width="7" height="5" rx="1.5" />
      <rect x="14" y="12" width="7" height="9" rx="1.5" />
      <rect x="3" y="16" width="7" height="5" rx="1.5" />
    </Icone>
  ),
  recettes: (p) => (
    <Icone {...p}>
      <path d="M12 2.5 21 7.5v9L12 21.5 3 16.5v-9z" />
      <path d="M12 2.5v19M3 7.5l9 5 9-5" />
    </Icone>
  ),
  historique: (p) => (
    <Icone {...p}>
      <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
      <path d="M3 3v5h5M12 7v5l3 2" />
    </Icone>
  ),
  carte: (p) => (
    <Icone {...p}>
      <path d="M9 4 3 6v14l6-2 6 2 6-2V4l-6 2z" />
      <path d="M9 4v14M15 6v14" />
    </Icone>
  ),
  localites: (p) => (
    <Icone {...p}>
      <path d="M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21z" />
      <circle cx="12" cy="9.5" r="2.5" />
    </Icone>
  ),
  batiments: (p) => (
    <Icone {...p}>
      <path d="M3 21h18M5 21V9l7-5 7 5v12" />
      <path d="M9 21v-6h6v6" />
    </Icone>
  ),
  organisations: (p) => (
    <Icone {...p}>
      <circle cx="9" cy="8" r="3" />
      <path d="M3 20a6 6 0 0 1 12 0" />
      <circle cx="17" cy="9" r="2.5" />
      <path d="M16 14.5a5 5 0 0 1 5 5.5" />
    </Icone>
  ),
  organigramme: (p) => (
    <Icone {...p}>
      <rect x="9" y="3" width="6" height="5" rx="1" />
      <rect x="3" y="16" width="6" height="5" rx="1" />
      <rect x="15" y="16" width="6" height="5" rx="1" />
      <path d="M12 8v4M6 16v-4h12v4" />
    </Icone>
  ),
  biens: (p) => (
    <Icone {...p}>
      <path d="M3 7h12v8H3z" />
      <path d="M15 10h3.5L21 13v2h-6" />
      <circle cx="7" cy="18" r="2" />
      <circle cx="17" cy="18" r="2" />
    </Icone>
  ),
  gestionnaires: (p) => (
    <Icone {...p}>
      <circle cx="8" cy="15" r="4" />
      <path d="M11 12 20 3M16 7l3 3M14 9l2 2" />
    </Icone>
  ),
  personnages: (p) => (
    <Icone {...p}>
      <circle cx="12" cy="8" r="4" />
      <path d="M4 21a8 8 0 0 1 16 0" />
    </Icone>
  ),
  referentiel: (p) => (
    <Icone {...p}>
      <path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z" />
      <path d="M4 19V5M9 7h6" />
    </Icone>
  ),
  points: (p) => (
    <Icone {...p}>
      <circle cx="12" cy="12" r="9" />
      <path d="M9.5 9.5a2.5 2.5 0 0 1 4.8 1c0 1.7-2.3 2-2.3 3.5M12 17.5h.01" />
    </Icone>
  ),
  parametres: (p) => (
    <Icone {...p}>
      <path d="M4 7h10M18 7h2M4 17h4M12 17h8" />
      <circle cx="16" cy="7" r="2" />
      <circle cx="10" cy="17" r="2" />
    </Icone>
  ),
  campagnes: (p) => (
    <Icone {...p}>
      <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
    </Icone>
  ),
  accueil: (p) => (
    <Icone {...p}>
      <path d="M12 3c-1.5 2.2-3 3.4-3 5.6A3 3 0 0 0 12 11.6a3 3 0 0 0 3-3C15 6.4 13.5 5.2 12 3z" />
      <path d="M5 21h14M7 21l1.2-6.5h7.6L17 21M9.5 14.5V12.6M14.5 14.5V12.6" />
    </Icone>
  ),
  calendrier: (p) => (
    <Icone {...p}>
      <rect x="3" y="5" width="18" height="16" rx="2" />
      <path d="M3 10h18M8 3v4M16 3v4" />
    </Icone>
  ),
  annuler: (p) => (
    <Icone {...p}>
      <path d="M9 14 4 9l5-5" />
      <path d="M4 9h11a5 5 0 0 1 0 10h-3" />
    </Icone>
  ),
  retablir: (p) => (
    <Icone {...p}>
      <path d="m15 14 5-5-5-5" />
      <path d="M20 9H9a5 5 0 0 0 0 10h3" />
    </Icone>
  ),
  suivant: (p) => (
    <Icone {...p}>
      <path d="M5 12h14M13 6l6 6-6 6" />
    </Icone>
  ),
  notes: (p) => (
    <Icone {...p}>
      <path d="M6 3h9l4 4v14H6z" />
      <path d="M15 3v4h4" />
      <path d="M9 12h7M9 16h7" />
    </Icone>
  ),
  inventaire: (p) => (
    <Icone {...p}>
      <path d="M8 7V5.5A2.5 2.5 0 0 1 10.5 3h3A2.5 2.5 0 0 1 16 5.5V7" />
      <path d="M6 7h12l1.5 12.5a1.5 1.5 0 0 1-1.5 1.5H6a1.5 1.5 0 0 1-1.5-1.5L6 7Z" />
      <path d="M9.5 12.5h5" />
    </Icone>
  ),
  modeles: (p) => (
    <Icone {...p}>
      <path d="M12 3l2.4 5 5.4.7-4 3.7 1 5.4L12 15.3 7.2 17.8l1-5.4-4-3.7 5.4-.7z" />
    </Icone>
  ),
  fiole: (p) => (
    <Icone {...p}>
      <path d="M9 3h6M10 3v6L4.5 18.5A2 2 0 0 0 6.2 21.5h11.6a2 2 0 0 0 1.7-3L14 9V3" />
      <path d="M7 15h10" />
    </Icone>
  ),
  recherche: (p) => (
    <Icone {...p}>
      <circle cx="11" cy="11" r="6.5" />
      <path d="m20 20-4.2-4.2" />
    </Icone>
  ),
  livre: (p) => (
    <Icone {...p}>
      <path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v15H6.5A2.5 2.5 0 0 0 4 20.5z" />
      <path d="M4 20.5A2.5 2.5 0 0 0 6.5 23H20v-5" />
    </Icone>
  ),
  adversaires: (p) => (
    <Icone {...p}>
      <path d="M12 3c4 0 7 2.6 7 6.5 0 2.4-1.2 4.1-2.8 5.1V18h-8.4v-3.4C6.2 13.6 5 11.9 5 9.5 5 5.6 8 3 12 3z" />
      <path d="M9.5 10.5h.01M14.5 10.5h.01M10 21v-3M14 21v-3" />
    </Icone>
  ),
  magie: (p) => (
    <Icone {...p}>
      <path d="m4 20 10-10M14 4l1 3 3 1-3 1-1 3-1-3-3-1 3-1zM19 13l.6 1.4L21 15l-1.4.6L19 17l-.6-1.4L17 15l1.4-.6z" />
    </Icone>
  ),
  de: (p) => (
    <Icone {...p}>
      <path d="M12 2.5 20.5 7.5v9L12 21.5 3.5 16.5v-9z" />
      <path d="M3.5 7.5 12 12.5l8.5-5M12 12.5v9" />
    </Icone>
  ),
  eclair: (p) => (
    <Icone {...p}>
      <path d="M13 2 4 14h7l-1 8 9-12h-7z" />
    </Icone>
  ),
  fermer: (p) => (
    <Icone {...p}>
      <path d="M6 6l12 12M18 6 6 18" />
    </Icone>
  ),
  plus: (p) => (
    <Icone {...p}>
      <path d="M12 5v14M5 12h14" />
    </Icone>
  ),
} satisfies Record<string, (p: P) => ReactElement> & Record<Page, (p: P) => ReactElement>;

export const icones: Record<string, (p: P) => ReactElement> = dessins;
