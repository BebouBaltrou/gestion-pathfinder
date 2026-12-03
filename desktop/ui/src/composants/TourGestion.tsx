// Tour de gestion de l'intermède : un panneau qui reste ouvert à droite et guide, étape par étape, à travers
// ce qu'on fait d'habitude entre deux séances (faire passer le temps, encaisser, suivre les chantiers, régler
// les alertes, relire). Il n'ajoute aucune règle : chaque étape ouvre la page qui fait le travail.

import { useEffect, useState } from "react";
import type { Outils, Page } from "../App";
import { api, formaterPo, type TableauDeBord } from "../api";

export const EVENEMENT_TOUR = "gestion-pathfinder:tour-gestion";

type Etape = { titre: string; aide: string };
const ETAPES: Etape[] = [
  { titre: "Faire passer le temps", aide: "Combien de jours se sont écoulés depuis la dernière séance ?" },
  { titre: "Encaisser les recettes", aide: "Les jours de recettes en attente, localité par localité." },
  { titre: "Suivre les chantiers", aide: "Constructions, extensions et recrutements en cours." },
  { titre: "Régler les alertes", aide: "Tests de prestige, trésoreries, usure des capitaux." },
  { titre: "Relire la période", aide: "Le résumé des opérations, à garder en note de session." },
];

export function TourGestion({ outils, onFermer }: { outils: Outils; onFermer: () => void }) {
  const [etape, setEtape] = useState(0);
  const [t, setT] = useState<TableauDeBord | null>(null);
  const [jours, setJours] = useState(1);
  useEffect(() => {
    api.tableauDeBord().then(setT, () => setT(null));
  }, [outils.version]);
  const aller = (p: Page) => outils.aller(p);
  const bloque = outils.etat.combatEnCours;
  const attente = new Map(outils.etat.entete?.pastilles ?? []).get("recettes");

  return (
    <aside className="tour-gestion" aria-label="Tour de gestion de l'intermède">
      <header>
        <div>
          <small>Tour de gestion · étape {etape + 1} sur {ETAPES.length}</small>
          <h2>{ETAPES[etape].titre}</h2>
        </div>
        <button className="bouton discret" onClick={onFermer} aria-label="Fermer le tour de gestion">
          Fermer
        </button>
      </header>
      <ol className="tour-etapes" aria-hidden="true">
        {ETAPES.map((e, i) => (
          <li key={e.titre} className={i === etape ? "actif" : i < etape ? "fait" : ""} onClick={() => setEtape(i)} title={e.titre} />
        ))}
      </ol>
      <p className="doux">{ETAPES[etape].aide}</p>

      <div className="tour-corps">
        {etape === 0 && (
          <>
            <p>
              Nous sommes le <strong>{outils.etat.entete?.date}</strong> (jour {outils.etat.entete?.jour}).
            </p>
            <div className="ligne" style={{ gap: 8, alignItems: "center", flexWrap: "wrap" }}>
              <input type="number" min={1} max={365} value={jours} onChange={(e) => setJours(Math.max(1, Math.min(365, Number(e.target.value) || 1)))} style={{ width: 80 }} aria-label="Nombre de jours" />
              <span>jour(s)</span>
              <button className="bouton principal" disabled={bloque} onClick={() => outils.agir(api.avancer(jours))}>
                Avancer
              </button>
            </div>
            <p className="doux">Chaque jour compte pour les recettes, les chantiers et les salaires (tout reste annulable).</p>
          </>
        )}
        {etape === 1 && (
          <>
            <p>{attente ? <>Recettes en attente depuis <strong>{attente}</strong>.</> : "Aucune recette en attente."}</p>
            {(t?.localites ?? []).map((l) => (
              <div key={l.id} className="tour-ligne">
                <span>{l.nom}</span>
                <span className="doux">{formaterPo(l.tresorerie.pc)}</span>
              </div>
            ))}
            <button className="bouton principal" onClick={() => aller("recettes")}>Ouvrir les recettes</button>
          </>
        )}
        {etape === 2 && (
          <>
            {(t?.travaux ?? []).length === 0 && <p>Aucun chantier en cours.</p>}
            {(t?.travaux ?? []).map((w) => (
              <div key={w.titre + w.detail} className="tour-ligne colonne">
                <span>
                  <strong>{w.titre}</strong> <small className="doux">{w.detail}</small>
                </span>
                <span className="accueil-barre">
                  <i style={{ width: `${Math.round(w.avancement * 100)}%` }} />
                </span>
              </div>
            ))}
            <div className="ligne" style={{ gap: 8, flexWrap: "wrap" }}>
              <button className="bouton principal" onClick={() => aller("batiments")}>Bâtiments</button>
              <button className="bouton" onClick={() => aller("organisations")}>Organisations</button>
              <button className="bouton" onClick={() => aller("gestionnaires")}>Gestionnaires</button>
            </div>
          </>
        )}
        {etape === 3 && (
          <>
            {(t?.prestige ?? []).map((p) => (
              <div key={p.localite} className="tour-ligne grave">Test de prestige à {p.nom} (DD {p.dd})</div>
            ))}
            {(t?.alertes ?? []).map((a) => (
              <div key={a.texte} className={"tour-ligne" + (a.grave ? " grave" : "")}>{a.texte}</div>
            ))}
            {t && t.prestige.length === 0 && t.alertes.length === 0 && <p>Aucune alerte. Tout va bien dans vos domaines.</p>}
            <button className="bouton principal" onClick={() => aller("tableau")}>Vue d'ensemble</button>
          </>
        )}
        {etape === 4 && (
          <>
            <p>L'historique propose un résumé de la période, à copier pour le groupe ou à garder en note.</p>
            <button className="bouton principal" onClick={() => aller("historique")}>Historique et résumé</button>
          </>
        )}
      </div>

      <footer>
        <button className="bouton" disabled={etape === 0} onClick={() => setEtape((e) => e - 1)}>
          ← Précédent
        </button>
        {etape < ETAPES.length - 1 ? (
          <button className="bouton principal" onClick={() => setEtape((e) => e + 1)}>
            Suivant →
          </button>
        ) : (
          <button className="bouton principal" onClick={onFermer}>
            Terminer
          </button>
        )}
      </footer>
    </aside>
  );
}
