// Barre du haut de la V2 : la campagne, les six espaces, les outils du jour ; puis, sous elle, les pages de
// l'espace actif. Remplace la barre latérale (qui reste disponible : Paramètres > Apparence > Disposition).

import type { ReactNode } from "react";
import type { Page } from "../App";
import { icones } from "../icones";
import { ESPACES, espaceDe } from "../navigation";

export function BarreEspaces({
  pageActive,
  aller,
  allerEspace,
  campagne,
  pastilles,
  outils,
}: {
  pageActive: Page;
  aller: (p: Page) => void;
  allerEspace: (id: string) => void;
  campagne: string | null;
  pastilles: Map<string, string>;
  outils: ReactNode;
}) {
  const espace = espaceDe(pageActive);
  const actif = !!campagne;
  return (
    <>
      <header className="barre-espaces">
        <button
          type="button"
          className={"marque-compacte" + (pageActive === "campagnes" ? " actif" : "")}
          onClick={() => aller("campagnes")}
          title="Changer de campagne, importer, exporter"
        >
          <svg width="30" height="30" viewBox="0 0 48 48" aria-hidden="true">
            <path d="M24 2 L25.9 19.4 L33.2 14.8 L28.6 22.1 L46 24 L28.6 25.9 L33.2 33.2 L25.9 28.6 L24 46 L22.1 28.6 L14.8 33.2 L19.4 25.9 L2 24 L19.4 22.1 L14.8 14.8 L22.1 19.4 Z" fill="currentColor" />
          </svg>
          <span className="marque-compacte-texte">
            <small>Campagne</small>
            <strong>{campagne ?? "Aucune campagne"}</strong>
          </span>
        </button>

        <nav className="espaces" aria-label="Espaces">
          {ESPACES.map((e, i) => {
            const nb = e.pages.map(([p]) => pastilles.get(p)).find(Boolean);
            return (
              <button
                key={e.id}
                type="button"
                className={"espace-onglet" + (espace?.id === e.id ? " actif" : "")}
                aria-current={espace?.id === e.id ? "page" : undefined}
                disabled={!actif}
                onClick={() => allerEspace(e.id)}
                title={`${e.nom} — ${e.resume} (Alt+${i + 1})`}
              >
                {(icones[e.icone] ?? icones.tableau)({ taille: 19 })}
                <span className="espace-nom">{e.nom}</span>
                {nb && <span className="pastille">{nb}</span>}
              </button>
            );
          })}
        </nav>

        <div className="barre-espaces-outils">
          {outils}
          <button
            type="button"
            className={"bouton icone" + (pageActive === "parametres" ? " principal" : "")}
            aria-label="Paramètres"
            title="Paramètres et apparence"
            disabled={!actif}
            onClick={() => aller("parametres")}
          >
            {icones.parametres({})}
          </button>
        </div>
      </header>

      {espace && espace.pages.length > 1 && (
        <div className="sous-navigation" role="tablist" aria-label={`Pages de ${espace.nom}`}>
          <span className="sous-navigation-titre">{espace.nom}</span>
          {espace.pages.map(([id, nom]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={pageActive === id}
              className={"sous-onglet" + (pageActive === id ? " actif" : "")}
              onClick={() => aller(id)}
            >
              {nom}
              {pastilles.get(id) && <span className="pastille">{pastilles.get(id)}</span>}
            </button>
          ))}
        </div>
      )}
    </>
  );
}
