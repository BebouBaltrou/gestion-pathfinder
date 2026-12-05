// « Ce soir » : la page d'accueil de la V2. Elle relie tout ce qui compte pour la prochaine séance
// (le groupe, ce qui attend une décision, ce qui vient de se passer, les notes épinglées) et ouvre les
// espaces. Elle ne calcule rien : elle rassemble des vues déjà calculées par le cœur.

import { useEffect, useState } from "react";
import type { Outils, Page } from "../App";
import { api, formaterPo, type LigneJournal, type SuiviPoints, type TableauDeBord } from "../api";
import type { AventureVue } from "../aventure-types";
import type { LignePersonnage } from "../fiche-types";
import type { NoteVue } from "../notes-types";
import { icones } from "../icones";
import { ouvrirLien } from "../lien-interne";
import { ESPACES } from "../navigation";
import { imagePortrait } from "../composants/Portrait";
import { Markdown } from "../composants/Markdown";
import { EVENEMENT_TOUR } from "../composants/TourGestion";

type AFaire = { texte: string; grave: boolean; page: Page; action: string };

export function Accueil({ outils, allerEspace }: { outils: Outils; allerEspace: (id: string) => void }) {
  const [pjs, setPjs] = useState<LignePersonnage[] | null>(null);
  const [aventure, setAventure] = useState<AventureVue | null>(null);
  const [tableau, setTableau] = useState<TableauDeBord | null>(null);
  const [recent, setRecent] = useState<LigneJournal[]>([]);
  const [notes, setNotes] = useState<NoteVue[]>([]);
  const [suivi, setSuivi] = useState<SuiviPoints | null>(null);
  const [premiersMasques, setPremiersMasques] = useState(() => {
    try {
      return window.localStorage.getItem("gestion-pathfinder.premiers-pas") === "non";
    } catch {
      return false;
    }
  });

  useEffect(() => {
    api.listePersonnages().then(setPjs, () => setPjs([]));
    api.aventureVue().then(setAventure, () => setAventure(null));
    api.tableauDeBord().then(setTableau, () => setTableau(null));
    api.pageHistorique().then((h) => setRecent(h?.journal.slice(0, 7) ?? []), () => setRecent([]));
    api.listeNotes({ epinglesSeulement: true }).then((n) => setNotes(n.slice(0, 3)), () => setNotes([]));
  }, [outils.version]);
  useEffect(() => {
    api.suiviPoints().then(setSuivi, () => setSuivi(null));
  }, []);

  const entete = outils.etat.entete;
  if (!entete) return null;
  const enAventure = !!aventure?.actif;
  const combat = outils.etat.combatEnCours;

  // Ce qui attend une décision, du plus urgent au moins urgent
  const aFaire: AFaire[] = [];
  if (combat) aFaire.push({ texte: "Un combat est en cours.", grave: true, page: "aventure", action: "Reprendre" });
  for (const a of entete.anomalies.slice(0, 1))
    aFaire.push({ texte: `${entete.anomalies.length} événement(s) ignoré(s) au chargement (${a}).`, grave: true, page: "historique", action: "Voir" });
  for (const p of tableau?.prestige ?? [])
    aFaire.push({ texte: `Test de prestige à faire à ${p.nom} (DD ${p.dd}).`, grave: true, page: "tableau", action: "Résoudre" });
  for (const a of tableau?.alertes ?? [])
    aFaire.push({ texte: a.texte, grave: a.grave, page: (a.page as Page) || "tableau", action: "Ouvrir" });
  for (const pj of pjs ?? [])
    if (pj.fiche && pj.fiche.niveauxEnAttente > 0)
      aFaire.push({ texte: `${pj.nom} peut monter de niveau (${pj.fiche.niveauxEnAttente} niveau(x) en attente).`, grave: false, page: "personnages", action: "Monter" });
  if (suivi && suivi.aConfirmer > 0)
    aFaire.push({ texte: `${suivi.aConfirmer} règle(s) du livre attendent une décision avec le MJ.`, grave: false, page: "points", action: "Trancher" });

  // Premiers pas : un guide tant que la campagne est neuve (masquable)
  const etapes: [string, boolean, Page][] = [
    ["Créer un héros", (pjs ?? []).length > 0, "personnages"],
    ["Remplir sa fiche (race, classe, caractéristiques)", (pjs ?? []).some((p) => p.fiche !== null), "personnages"],
    ["Fonder une localité (pour l'intermède)", (tableau?.localites.length ?? 0) > 0, "localites"],
    ["Partir à l'aventure", enAventure || recent.length > 3, "aventure"],
    ["Épingler une première note", notes.length > 0, "notes"],
  ];
  const premiersPas = !premiersMasques && pjs !== null && etapes.some(([, fait]) => !fait);

  const santeDe = (id: number) => aventure?.personnages.find((p) => p.id === id) ?? null;

  return (
    <div className="page accueil">
      <section className="accueil-tete">
        <div className="accueil-titre">
          <span className="accueil-sur-titre">{enAventure ? "Aventure en cours" : "Entre deux séances"}</span>
          <h1>{entete.campagne}</h1>
          <p>
            {entete.date} · jour {entete.jour}
            {enAventure && aventure?.horloge ? ` · ${aventure.personnages.length} héros en route` : ""}
          </p>
        </div>
        <div className="accueil-actions">
          <button className="bouton principal grand" onClick={() => outils.aller("aventure")}>
            {icones.aventure({})} {combat ? "Retourner au combat" : enAventure ? "Reprendre l'aventure" : "Partir à l'aventure"}
          </button>
          <button className="bouton grand" disabled={combat} onClick={() => outils.agir(api.avancer(1))}>
            {icones.suivant({})} Jour suivant
          </button>
          <button className="bouton grand" onClick={() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true }))}>
            {icones.recherche({})} Chercher <kbd>Ctrl K</kbd>
          </button>
        </div>
      </section>

      {premiersPas && (
        <section className="carte premiers-pas">
          <div className="accueil-bloc-tete">
            <h2>Premiers pas</h2>
            <button
              className="bouton discret"
              onClick={() => {
                setPremiersMasques(true);
                try {
                  window.localStorage.setItem("gestion-pathfinder.premiers-pas", "non");
                } catch {
                  /* masqué jusqu'à la fermeture */
                }
              }}
            >
              Masquer
            </button>
          </div>
          <ol>
            {etapes.map(([texte, fait, page]) => (
              <li key={texte} className={fait ? "fait" : ""}>
                <span className="coche" aria-hidden="true">{fait ? "✓" : ""}</span>
                <span className="texte">{texte}</span>
                {!fait && (
                  <button className="bouton discret" onClick={() => outils.aller(page)}>
                    Y aller →
                  </button>
                )}
              </li>
            ))}
          </ol>
        </section>
      )}

      <section className="accueil-bloc">
        <div className="accueil-bloc-tete">
          <h2>Le groupe</h2>
          <button className="bouton discret" onClick={() => allerEspace("heros")}>
            Tous les héros →
          </button>
        </div>
        {pjs && pjs.length === 0 && (
          <div className="accueil-vide">
            <p>Aucun personnage pour l'instant.</p>
            <button className="bouton principal" onClick={() => outils.aller("personnages")}>
              Créer le premier héros
            </button>
          </div>
        )}
        <div className="accueil-groupe">
          {(pjs ?? []).map((pj) => {
            const sante = santeDe(pj.id);
            const image = imagePortrait(pj.id);
            const pct = sante ? Math.max(0, Math.min(100, (sante.pv / Math.max(1, sante.pvMax + sante.temporaires)) * 100)) : null;
            return (
              <button key={pj.id} type="button" className="carte-heros" onClick={() => ouvrirLien("pj", String(pj.id), outils.aller)}>
                <span className="carte-heros-portrait" aria-hidden="true">
                  {image ? <img src={image} alt="" /> : <span>{pj.nom.slice(0, 1).toUpperCase()}</span>}
                </span>
                <span className="carte-heros-texte">
                  <strong>{pj.nom}</strong>
                  <small>{pj.fiche ? `${pj.fiche.race} · ${pj.fiche.classes}` : "Fiche à créer"}</small>
                  <small className="doux">
                    {pj.lieu ?? "Sans localité"} · {formaterPo(pj.compte.pc)}
                  </small>
                </span>
                <span className="carte-heros-chiffres">
                  {pj.fiche && (
                    <>
                      <span title="Niveau">
                        <b>{pj.fiche.niveau}</b>niv.
                      </span>
                      <span title="Classe d'armure">
                        <b>{sante?.ca ?? pj.fiche.ca}</b>CA
                      </span>
                    </>
                  )}
                </span>
                {pct !== null && sante && (
                  <span className="carte-heros-pv" title={`${sante.pv} / ${sante.pvMax} PV`}>
                    <i className={pct > 50 ? "bon" : pct > 25 ? "moyen" : "bas"} style={{ width: `${pct}%` }} />
                    <em>
                      {sante.pv}/{sante.pvMax} PV{sante.etats.length > 0 ? ` · ${sante.etats.map((e) => e.nom).join(", ")}` : ""}
                    </em>
                  </span>
                )}
                {pj.fiche && pj.fiche.niveauxEnAttente > 0 && <span className="carte-heros-badge">Niveau à monter</span>}
              </button>
            );
          })}
        </div>
      </section>

      <div className="accueil-colonnes">
        <section className="accueil-bloc">
          <div className="accueil-bloc-tete">
            <h2>À faire</h2>
            <button className="bouton discret" onClick={() => window.dispatchEvent(new CustomEvent(EVENEMENT_TOUR))}>
              Tour de gestion pas à pas →
            </button>
          </div>
          {aFaire.length === 0 ? (
            <p className="accueil-calme">Tout est à jour. Bonne séance !</p>
          ) : (
            <ul className="accueil-liste">
              {aFaire.slice(0, 8).map((a, i) => (
                <li key={i} className={a.grave ? "grave" : ""}>
                  <span className="point" />
                  <span className="texte">{a.texte}</span>
                  <button className="bouton discret" onClick={() => outils.aller(a.page)}>
                    {a.action}
                  </button>
                </li>
              ))}
            </ul>
          )}
          {tableau && tableau.travaux.length > 0 && (
            <>
              <h3 className="accueil-sous-titre">Chantiers en cours</h3>
              <ul className="accueil-travaux">
                {tableau.travaux.slice(0, 4).map((t) => (
                  <li key={t.titre + t.detail} onClick={() => outils.aller(t.page as Page)}>
                    <span>
                      <strong>{t.titre}</strong> <small className="doux">{t.detail}</small>
                    </span>
                    <span className="accueil-barre">
                      <i style={{ width: `${Math.round(t.avancement * 100)}%` }} />
                    </span>
                    <small className="doux">{t.joursRestants !== null ? `${t.joursRestants} j` : ""}</small>
                  </li>
                ))}
              </ul>
            </>
          )}
        </section>

        <section className="accueil-bloc">
          <div className="accueil-bloc-tete">
            <h2>Dernièrement</h2>
            <button className="bouton discret" onClick={() => outils.aller("historique")}>
              Historique et résumé →
            </button>
          </div>
          {recent.length === 0 ? (
            <p className="accueil-calme">L'histoire commence ici.</p>
          ) : (
            <ol className="accueil-fil">
              {recent.map((e) => (
                <li key={e.numero}>
                  <small>jour {e.jour}</small>
                  <span>{e.texte}</span>
                </li>
              ))}
            </ol>
          )}
        </section>
      </div>

      {notes.length > 0 && (
        <section className="accueil-bloc">
          <div className="accueil-bloc-tete">
            <h2>Notes épinglées</h2>
            <button className="bouton discret" onClick={() => outils.aller("notes")}>
              Toutes les notes →
            </button>
          </div>
          <div className="accueil-notes">
            {notes.map((n) => (
              <div
                key={n.id}
                role="button"
                tabIndex={0}
                className="carte accueil-note"
                onClick={() => ouvrirLien("note", String(n.id), outils.aller)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") ouvrirLien("note", String(n.id), outils.aller);
                }}
              >
                <strong>{n.titre || "(sans titre)"}</strong>
                <small className="doux">{n.genreNom}</small>
                <div className="accueil-note-texte">
                  <Markdown texte={n.texte.length > 260 ? n.texte.slice(0, 260) + "…" : n.texte} />
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      <section className="accueil-bloc">
        <div className="accueil-bloc-tete">
          <h2>Espaces</h2>
          <span className="doux">Alt+1 à Alt+6 pour passer de l'un à l'autre</span>
        </div>
        <div className="accueil-espaces">
          {ESPACES.filter((e) => e.id !== "accueil").map((e) => (
            <div key={e.id} className="tuile-espace" role="group" aria-label={e.nom}>
              <button type="button" className="tuile-espace-tete" onClick={() => allerEspace(e.id)}>
                <span className="tuile-espace-icone">{(icones[e.icone] ?? icones.tableau)({ taille: 24 })}</span>
                <span>
                  <strong>{e.nom}</strong>
                  <small>{e.resume}</small>
                </span>
              </button>
              {e.pages.length > 1 && (
                <div className="tuile-espace-pages">
                  {e.pages.map(([id, nom]) => (
                    <button key={id} type="button" onClick={() => outils.aller(id)}>
                      {nom}
                    </button>
                  ))}
                </div>
              )}
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
