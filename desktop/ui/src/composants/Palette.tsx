// Palette Ctrl+K : une seule fenêtre pour aller partout et tout retrouver.
// Pages, actions du jour, personnages, notes et règles du livre (sorts, dons, états) avec leur source.
// Inspirée des barres de commande (Foundry VTT, éditeurs de code) et de la recherche d'Archives of Nethys.

import { useEffect, useMemo, useRef, useState, type KeyboardEvent as EvenementClavier, type ReactElement } from "react";
import type { Outils, Page } from "../App";
import { api, type ResultatRegle } from "../api";
import { icones } from "../icones";
import { ouvrirLien } from "../lien-interne";
import type { LignePersonnage } from "../fiche-types";
import type { NoteVue } from "../notes-types";
import { estExpressionDes, lancer, type Jet } from "../des";

// Jets de dés de la session (gardés quand la palette se ferme, perdus à la fermeture de l'application).
let historiqueJets: Jet[] = [];

/** Une action rapide proposée par la palette (avancer le temps, annuler…). */
export type ActionPalette = {
  id: string;
  titre: string;
  sous?: string;
  raccourci?: string;
  icone: string;
  desactivee?: boolean;
  executer: () => void;
};

type Entree = {
  id: string;
  groupe: string;
  titre: string;
  sous?: string;
  raccourci?: string;
  icone: (p: { taille?: number }) => ReactElement;
  regle?: ResultatRegle;
  executer?: () => void;
};

const NOM_GENRE: Record<ResultatRegle["genre"], string> = { etat: "État", sort: "Sort", don: "Don" };

/** Minuscules sans accents (même repli que le cœur, `vues::recherche::replier`). */
export function replier(t: string): string {
  return t
    .replace(/[œŒ]/g, "oe")
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/’/g, "'");
}

/** 0 = nom exact, 1 = début du nom, 2 = début d'un mot, 3 = ailleurs ; null = absent. */
function score(nom: string, q: string): number | null {
  const n = replier(nom);
  if (n === q) return 0;
  if (n.startsWith(q)) return 1;
  if (n.split(/[^a-z0-9]+/).some((m) => m.startsWith(q))) return 2;
  if (n.includes(q)) return 3;
  return null;
}

function filtrer<T extends { titre: string; sous?: string }>(liste: T[], q: string): T[] {
  if (!q) return liste;
  return liste
    .map((e) => ({ e, s: score(e.titre, q) ?? (e.sous && replier(e.sous).includes(q) ? 4 : null) }))
    .filter((x): x is { e: T; s: number } => x.s !== null)
    .sort((a, b) => a.s - b.s)
    .map((x) => x.e);
}

/** Lien de note vers une règle : « [[sort:Slow|Lenteur]] ». */
export function lienRegle(r: ResultatRegle): string {
  return `[[${r.genre}:${r.cle}|${r.titre}]]`;
}

export function Palette({
  outils,
  pages,
  actions,
  requeteInitiale = "",
  onFermer,
}: {
  outils: Outils;
  pages: [Page, string][];
  actions: ActionPalette[];
  requeteInitiale?: string;
  onFermer: () => void;
}) {
  const [requete, setRequete] = useState(requeteInitiale);
  const [actif, setActif] = useState(0);
  const [pjs, setPjs] = useState<LignePersonnage[]>([]);
  const [notes, setNotes] = useState<NoteVue[]>([]);
  const [regles, setRegles] = useState<ResultatRegle[]>([]);
  const [cherche, setCherche] = useState(false);
  const [copie, setCopie] = useState<string | null>(null);
  const [jets, setJets] = useState<Jet[]>(historiqueJets);
  const lancerDes = (expression: string) => {
    const j = lancer(expression);
    if (!j) return;
    historiqueJets = [j, ...historiqueJets].slice(0, 8);
    setJets(historiqueJets);
  };
  const champ = useRef<HTMLInputElement>(null);
  const liste = useRef<HTMLDivElement>(null);
  const q = replier(requete.trim());

  useEffect(() => {
    const avant = document.activeElement as HTMLElement | null;
    champ.current?.focus();
    champ.current?.select();
    api.listePersonnages().then(setPjs, () => setPjs([]));
    return () => avant?.focus?.();
  }, []);

  // Règles et notes : demandées au cœur après une courte pause de frappe ; une réponse périmée est ignorée.
  useEffect(() => {
    if (q.length < 2) {
      setRegles([]);
      setNotes([]);
      setCherche(false);
      return;
    }
    let perime = false;
    setCherche(true);
    const minuterie = window.setTimeout(() => {
      Promise.all([
        api.rechercherRegles(requete.trim()).catch(() => [] as ResultatRegle[]),
        api.listeNotes({ texte: requete.trim() }).catch(() => [] as NoteVue[]),
      ]).then(([r, n]) => {
        if (perime) return;
        setRegles(r);
        setNotes(n.slice(0, 6));
        setCherche(false);
      });
    }, 140);
    return () => {
      perime = true;
      window.clearTimeout(minuterie);
    };
  }, [q, requete]);

  const entrees: Entree[] = useMemo(() => {
    const aller = (p: Page) => () => {
      outils.aller(p);
      onFermer();
    };
    const lesActions: Entree[] = filtrer(
      actions.filter((a) => !a.desactivee),
      q,
    ).map((a) => ({
      id: "action:" + a.id,
      groupe: "Actions",
      titre: a.titre,
      sous: a.sous,
      raccourci: a.raccourci,
      icone: icones[a.icone] ?? icones.eclair,
      executer: () => {
        onFermer();
        a.executer();
      },
    }));
    const lesPages: Entree[] = filtrer(
      pages.map(([id, nom]) => ({ id, titre: nom })),
      q,
    ).map((p) => ({
      id: "page:" + p.id,
      groupe: "Pages",
      titre: p.titre,
      sous: "Aller à la page",
      icone: icones[p.id] ?? icones.tableau,
      executer: aller(p.id),
    }));
    const lesPjs: Entree[] = (q ? filtrer(pjs.map((p) => ({ ...p, titre: p.nom, sous: p.lieu ?? undefined })), q) : [])
      .slice(0, 6)
      .map((p) => ({
        id: "pj:" + p.id,
        groupe: "Personnages",
        titre: p.nom,
        sous: p.lieu ? `Fiche du personnage · ${p.lieu}` : "Fiche du personnage",
        icone: icones.personnages,
        executer: () => {
          ouvrirLien("pj", String(p.id), outils.aller);
          onFermer();
        },
      }));
    const lesNotes: Entree[] = notes.map((n) => ({
      id: "note:" + n.id,
      groupe: "Notes",
      titre: n.titre || "(sans titre)",
      sous: n.genreNom,
      icone: icones.notes,
      executer: () => {
        ouvrirLien("note", String(n.id), outils.aller);
        onFermer();
      },
    }));
    const lesRegles: Entree[] = regles.map((r) => ({
      id: `regle:${r.genre}:${r.cle}`,
      groupe: "Règles du livre",
      titre: r.titre,
      sous: `${NOM_GENRE[r.genre]} · ${r.sousTitre}`,
      icone: icones.livre,
      regle: r,
    }));
    const lesDes: Entree[] = estExpressionDes(requete)
      ? [
          {
            id: "des:" + requete,
            groupe: "Dés",
            titre: `Lancer ${requete.trim()}`,
            sous: "Tirage au hasard (Entrée pour relancer)",
            icone: icones.de,
            executer: () => lancerDes(requete),
          },
        ]
      : [];
    // Sans requête : les actions et les pages ; avec une requête, les règles passent devant les pages.
    return q
      ? [...lesDes, ...lesActions, ...lesPjs, ...lesRegles, ...lesNotes, ...lesPages]
      : [...lesActions, ...lesPages];
  }, [actions, pages, pjs, notes, regles, q, requete, outils, onFermer]);

  useEffect(() => setActif(0), [q]);
  useEffect(() => {
    if (actif >= entrees.length) setActif(Math.max(0, entrees.length - 1));
  }, [entrees.length, actif]);
  useEffect(() => {
    liste.current?.querySelector(`[data-index="${actif}"]`)?.scrollIntoView({ block: "nearest" });
  }, [actif]);

  const choisie = entrees[actif];
  const regle = choisie?.regle ?? null;

  const copierLien = async (r: ResultatRegle) => {
    const lien = lienRegle(r);
    try {
      await navigator.clipboard.writeText(lien);
      setCopie(lien);
    } catch {
      setCopie(null);
    }
  };

  const valider = (e: Entree | undefined) => {
    if (!e) return;
    if (e.executer) e.executer();
    else if (e.regle) copierLien(e.regle);
  };

  const clavier = (e: EvenementClavier) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setActif((i) => (entrees.length ? (i + 1) % entrees.length : 0));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActif((i) => (entrees.length ? (i - 1 + entrees.length) % entrees.length : 0));
    } else if (e.key === "Enter") {
      e.preventDefault();
      valider(choisie);
    } else if (e.key === "Escape") {
      e.preventDefault();
      onFermer();
    }
  };

  let groupePrecedent = "";
  return (
    <div className="palette-voile" onMouseDown={onFermer}>
      <div
        className={"palette" + (regle ? " avec-apercu" : "")}
        role="dialog"
        aria-modal="true"
        aria-label="Recherche et commandes"
        onMouseDown={(e) => e.stopPropagation()}
        onKeyDown={clavier}
      >
        <div className="palette-champ">
          {icones.recherche({ taille: 20 })}
          <input
            ref={champ}
            value={requete}
            onChange={(e) => {
              setRequete(e.target.value);
              setCopie(null);
            }}
            placeholder="Chercher une page, un PJ, une note, un sort, un don, un état… ou lancer « 1d20+5 »"
            aria-label="Recherche"
            aria-controls="palette-liste"
            aria-activedescendant={choisie ? `palette-${actif}` : undefined}
            role="combobox"
            aria-expanded="true"
            spellCheck={false}
          />
          {cherche && <span className="palette-attente" aria-hidden="true" />}
          <kbd>Échap</kbd>
        </div>
        {jets.length > 0 && (estExpressionDes(requete) || !q) && (
          <div className="palette-des" aria-live="polite">
            <div className="palette-des-dernier">
              <strong>{jets[0].total}</strong>
              <span>
                <b>{jets[0].expression}</b> {jets[0].detail}
              </span>
            </div>
            {jets.length > 1 && (
              <div className="palette-des-historique">
                {jets.slice(1).map((j, i) => (
                  <span key={i} title={`${j.heure} · ${j.detail}`}>
                    {j.expression} → <b>{j.total}</b>
                  </span>
                ))}
              </div>
            )}
          </div>
        )}
        <div className="palette-corps">
          <div className="palette-liste" id="palette-liste" role="listbox" ref={liste} aria-label="Résultats">
            {entrees.length === 0 && (
              <div className="palette-vide">
                {q.length < 2 ? "Tapez au moins deux lettres pour chercher dans le livre." : cherche ? "Recherche…" : `Rien trouvé pour « ${requete.trim()} ».`}
              </div>
            )}
            {entrees.map((e, i) => {
              const titreGroupe = e.groupe !== groupePrecedent ? e.groupe : null;
              groupePrecedent = e.groupe;
              return (
                <div key={e.id}>
                  {titreGroupe && <div className="palette-groupe">{titreGroupe}</div>}
                  <div
                    id={`palette-${i}`}
                    data-index={i}
                    role="option"
                    aria-selected={i === actif}
                    className={"palette-entree" + (i === actif ? " actif" : "")}
                    onMouseMove={() => i !== actif && setActif(i)}
                    onClick={() => valider(e)}
                  >
                    <span className="palette-icone">{e.icone({ taille: 18 })}</span>
                    <span className="palette-textes">
                      <strong>{e.titre}</strong>
                      {e.sous && <small>{e.sous}</small>}
                    </span>
                    {e.raccourci && <kbd>{e.raccourci}</kbd>}
                  </div>
                </div>
              );
            })}
          </div>
          {regle && (
            <article className="palette-apercu" aria-label={`Fiche : ${regle.titre}`}>
              <div className="palette-apercu-genre">{NOM_GENRE[regle.genre]}</div>
              <h2>{regle.titre}</h2>
              <p className="doux">{regle.sousTitre}</p>
              {regle.details.length > 0 && (
                <dl>
                  {regle.details.map(([l, v]) => (
                    <div key={l}>
                      <dt>{l}</dt>
                      <dd>{v}</dd>
                    </div>
                  ))}
                </dl>
              )}
              <div className="palette-apercu-texte">
                {regle.texte.split(/\n+/).map((p, i) => (
                  <p key={i}>{p}</p>
                ))}
              </div>
              <footer>
                <span className="source">{regle.source ?? "Source à préciser"}</span>
                <button type="button" className="bouton discret" onClick={() => copierLien(regle)}>
                  {copie === lienRegle(regle) ? "Lien copié ✓" : "Copier le lien pour les notes"}
                </button>
              </footer>
            </article>
          )}
        </div>
        <div className="palette-pied">
          <span><kbd>↑</kbd><kbd>↓</kbd> choisir</span>
          <span><kbd>Entrée</kbd> ouvrir{regle ? " / copier le lien" : ""}</span>
          <span><kbd>Ctrl</kbd>+<kbd>K</kbd> ouvrir ou fermer</span>
          <span><kbd>Alt</kbd>+<kbd>1</kbd>…<kbd>5</kbd> pages favorites</span>
        </div>
      </div>
    </div>
  );
}
