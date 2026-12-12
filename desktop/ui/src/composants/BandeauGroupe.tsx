// Bandeau « Groupe » : pendant une aventure, la santé, la CA et les états de chaque PJ restent visibles
// sur toutes les pages (inspiré du suivi de groupe de D&D Beyond). Un clic sur un état ouvre sa règle
// (texte du Manuel des joueurs) dans la palette ; un clic sur un nom ouvre la page Aventure.

import { useEffect, useState } from "react";
import type { Outils } from "../App";
import { api } from "../api";
import type { AventureVue } from "../aventure-types";
import { ouvrirLien } from "../lien-interne";
import { PastilleSante } from "./jeu";

export const CLE_BANDEAU = "gestion-pathfinder.bandeau-groupe";

export function bandeauVisible(): boolean {
  try {
    return window.localStorage.getItem(CLE_BANDEAU) !== "non";
  } catch {
    return true;
  }
}

export function BandeauGroupe({ outils, onMasquer }: { outils: Outils; onMasquer: () => void }) {
  const [vue, setVue] = useState<AventureVue | null>(null);
  useEffect(() => {
    api.aventureVue().then(setVue, () => setVue(null));
  }, [outils.version]);

  if (!vue?.actif || vue.personnages.length === 0) return null;
  return (
    <div className="bandeau-groupe" role="region" aria-label="Groupe en aventure">
      {vue.personnages.map((pj) => {
        const total = Math.max(1, pj.pvMax + pj.temporaires);
        const pct = Math.max(0, Math.min(100, (pj.pv / total) * 100));
        const niveau = pct > 50 ? "bon" : pct > 25 ? "moyen" : "bas";
        return (
          <div key={pj.id} className="groupe-pj">
            <button type="button" className="groupe-nom" onClick={() => outils.aller("aventure")} title="Ouvrir la page Aventure">
              {pj.nom}
            </button>
            <div className="groupe-pv" title={`${pj.pv} / ${pj.pvMax} PV${pj.temporaires ? ` (+${pj.temporaires} temporaires)` : ""}${pj.nonLetaux ? `, ${pj.nonLetaux} non létaux` : ""}`}>
              <span className={"groupe-jauge " + niveau}>
                <i style={{ width: `${pct}%` }} />
              </span>
              <strong>{pj.pv}</strong>
              <small>/{pj.pvMax}</small>
            </div>
            <span className="groupe-ca" title={`CA ${pj.ca} · contact ${pj.caContact}`}>
              CA <strong>{pj.ca}</strong>
            </span>
            {pj.santeCode !== "conscient" && <PastilleSante code={pj.santeCode} />}
            {pj.etats.map((e) => (
              <button
                key={e.id}
                type="button"
                className="groupe-etat"
                title={`Règle de l'état « ${e.nom} » (Manuel des joueurs)`}
                onClick={() => ouvrirLien("etat", e.id, outils.aller)}
              >
                {e.nom}
              </button>
            ))}
          </div>
        );
      })}
      <span className="espace" />
      <button type="button" className="bouton discret groupe-masquer" onClick={onMasquer} title="Masquer le bandeau (le réafficher par Ctrl+K)">
        Masquer
      </button>
    </div>
  );
}
