import { useCallback, useEffect, useRef, useState } from "react";
import { api, EtatApp, Retour } from "./api";
import { BarreProgression, chercherMiseAJour, miseAJourActive, Nouvelle, Progression, VERSION } from "./composants/MiseAJour";
import { NotesVersion, notesDepuisDerniereVersion } from "./changelog";
import { icones } from "./icones";
import { LimiteErreur } from "./composants/LimiteErreur";
import { Campagnes } from "./pages/Campagnes";
import { EnAttente } from "./pages/EnAttente";
import { Localites } from "./pages/Localites";
import { Batiments } from "./pages/Batiments";
import { Gestionnaires } from "./pages/Gestionnaires";
import { Biens } from "./pages/Biens";
import { Carte } from "./pages/Carte";
import { Historique } from "./pages/Historique";
import { Notes } from "./pages/Notes";
import { PanneauNotes } from "./composants/PanneauNotes";
import { Inventaire } from "./pages/Inventaire";
import { Parametres } from "./pages/Parametres";
import { Modeles } from "./pages/Modeles";
import { Points } from "./pages/Points";
import { Referentiel } from "./pages/Referentiel";
import { Organisations } from "./pages/Organisations";
import { Personnages } from "./pages/Personnages";
import { Recettes } from "./pages/Recettes";
import { Aventure } from "./pages/Aventure";
import { Tableau } from "./pages/Tableau";
import { Organigramme } from "./pages/Organigramme";
import { Statistiques } from "./pages/Statistiques";
import { Palette, type ActionPalette } from "./composants/Palette";
import { HoteConfirmation } from "./composants/Confirmation";
import { BandeauGroupe, bandeauVisible, CLE_BANDEAU } from "./composants/BandeauGroupe";
import { EVENEMENT_REGLE, type DemandeLien } from "./lien-interne";
import { BarreEspaces } from "./composants/BarreEspaces";
import { AideRaccourcis } from "./composants/AideRaccourcis";
import { EVENEMENT_TOUR, TourGestion } from "./composants/TourGestion";
import { Accueil } from "./pages/Accueil";
import { Adversaires } from "./pages/Adversaires";
import { ArbitreMagie } from "./pages/ArbitreMagie";
import { motion } from "motion/react";
import { dispositionEnregistree, ESPACES, espaceDe, EVENEMENT_DISPOSITION, type Disposition } from "./navigation";

export type Page =
  | "accueil" | "adversaires" | "magie" | "tableau" | "statistiques" | "aventure" | "recettes" | "historique" | "notes"
  | "localites" | "batiments" | "organisations" | "gestionnaires" | "biens" | "organigramme" | "personnages" | "inventaire"
  | "carte" | "referentiel" | "points" | "parametres" | "campagnes" | "modeles";

const NAVIGATION: { titre: string; pages: [Page, string][] }[] = [
  { titre: "Table de jeu", pages: [["accueil", "Ce soir"], ["aventure", "Aventure et combat"], ["adversaires", "Adversaires"], ["magie", "Arbitre de magie"]] },
  { titre: "Campagne", pages: [["tableau", "Tableau de bord"], ["statistiques", "Statistiques"], ["recettes", "Recettes"], ["notes", "Notes"], ["historique", "Historique"]] },
  {
    titre: "Domaines",
    pages: [["carte", "Carte de Golarion"], ["localites", "Localités"], ["batiments", "Bâtiments"], ["organisations", "Organisations"], ["gestionnaires", "Gestionnaires"], ["biens", "Biens"], ["organigramme", "Organigramme"], ["personnages", "Personnages"], ["inventaire", "Inventaire"], ["modeles", "Modèles personnels"]],
  },
  { titre: "Référence", pages: [["referentiel", "Référentiel"], ["points", "Points à confirmer"], ["parametres", "Paramètres"], ["campagnes", "Campagnes"]] },
];

export const NOMS_PAGES: Record<Page, string> = Object.fromEntries(
  NAVIGATION.flatMap((g) => g.pages),
) as Record<Page, string>;

// La dernière page ouverte est retrouvée au lancement suivant (sur cet ordinateur).
const CLE_PAGE = "gestion-pathfinder.page";
const TOUTES_PAGES = NAVIGATION.flatMap((g) => g.pages.map(([id]) => id));

function pageEnregistree(): Page {
  try {
    const p = window.localStorage.getItem(CLE_PAGE) as Page | null;
    return p && TOUTES_PAGES.includes(p) ? p : "accueil";
  } catch {
    return "accueil";
  }
}

/** Rend lisible une erreur technique (texte brut d'exception) avant de l'afficher. */
function messageErreur(err: unknown): string {
  const brut = err instanceof Error ? err.message : String(err);
  const texte = brut.replace(/^Error:\s*/, "").trim();
  return texte ? `Action impossible : ${texte}` : "Action impossible (erreur inconnue).";
}

type Notification = { id: number; genre: "ok" | "erreur" | "alerte"; texte: string };

/** Contexte passé aux pages : agir, puis tout se rafraîchit. */
export type Outils = {
  agir: (p: Promise<Retour>) => Promise<Retour | null>;
  aller: (p: Page) => void;
  version: number;
  etat: EtatApp;
};

export function App() {
  const [etat, setEtat] = useState<EtatApp | null>(null);
  const [page, setPageBrute] = useState<Page>(pageEnregistree);
  // téléphone : le menu de navigation est un tiroir, refermé à chaque changement de page
  const [menuOuvert, setMenuOuvert] = useState(false);
  const setPage = useCallback((p: Page) => {
    setPageBrute(p);
    setMenuOuvert(false);
    try {
      window.localStorage.setItem(CLE_PAGE, p);
    } catch {
      /* sans stockage, la page n'est pas retrouvée au prochain lancement */
    }
  }, []);
  const [version, setVersion] = useState(0);
  // Disposition (espaces ou barre latérale classique) et dernière page de chaque espace
  const [disposition, setDisposition] = useState<Disposition>(dispositionEnregistree);
  useEffect(() => {
    const changer = (e: Event) => setDisposition((e as CustomEvent<Disposition>).detail);
    window.addEventListener(EVENEMENT_DISPOSITION, changer);
    return () => window.removeEventListener(EVENEMENT_DISPOSITION, changer);
  }, []);
  const dernieres = useRef<Record<string, Page>>({});
  useEffect(() => {
    const e = espaceDe(page);
    if (e) dernieres.current[e.id] = page;
  }, [page]);
  const allerEspace = useCallback(
    (id: string) => {
      const e = ESPACES.find((x) => x.id === id);
      if (e) setPage(dernieres.current[id] ?? e.pages[0][0]);
    },
    [setPage],
  );
  const [panneauNotes, setPanneauNotes] = useState(false);
  // Mode table : la page Aventure seule, agrandie, sans barres (Alt+T)
  const [modeTable, setModeTable] = useState(false);
  const [tourGestion, setTourGestion] = useState(false);
  const [aide, setAide] = useState(false);
  useEffect(() => {
    const ouvrir = () => setTourGestion(true);
    window.addEventListener(EVENEMENT_TOUR, ouvrir);
    return () => window.removeEventListener(EVENEMENT_TOUR, ouvrir);
  }, []);
  // Palette Ctrl+K : null = fermée, sinon la recherche de départ
  const [palette, setPalette] = useState<string | null>(null);
  const [groupeVisible, setGroupeVisibleBrut] = useState(bandeauVisible);
  const setGroupeVisible = useCallback((v: boolean) => {
    setGroupeVisibleBrut(v);
    try {
      window.localStorage.setItem(CLE_BANDEAU, v ? "oui" : "non");
    } catch {
      /* choix gardé jusqu'à la fermeture */
    }
  }, []);
  const [notifs, setNotifs] = useState<Notification[]>([]);
  const prochain = useRef(1);

  const notifier = useCallback((genre: Notification["genre"], texte: string) => {
    const id = prochain.current++;
    setNotifs((n) => [...n.slice(-3), { id, genre, texte }]);
    window.setTimeout(() => setNotifs((n) => n.filter((x) => x.id !== id)), genre === "ok" ? 4500 : 9000);
  }, []);

  const rafraichir = useCallback(async () => {
    try {
      const e = await api.etatApp();
      setEtat(e);
      setVersion((v) => v + 1);
      if (!e.entete) setPageBrute("campagnes"); // sans mémoriser : la page choisie revient à l'ouverture
    } catch (err) {
      notifier("erreur", messageErreur(err));
    }
  }, [notifier]);

  const agir = useCallback(
    async (p: Promise<Retour>) => {
      try {
        const r = await p;
        notifier(!r.ok ? "erreur" : r.alerte ? "alerte" : "ok", r.message);
        await rafraichir();
        return r;
      } catch (err) {
        notifier("erreur", messageErreur(err));
        return null;
      }
    },
    [notifier, rafraichir],
  );

  useEffect(() => {
    rafraichir();
  }, [rafraichir]);

  // Mise à jour : une seule vérification au lancement, si l'option est active
  const [maj, setMaj] = useState<Nouvelle | null>(null);
  const [progressionMaj, setProgressionMaj] = useState<Progression | null>(null);
  useEffect(() => {
    if (miseAJourActive()) chercherMiseAJour().then(setMaj);
  }, []);

  // Résumé des changements, une seule fois après une mise à jour
  const [notesMaj, setNotesMaj] = useState<NotesVersion[]>([]);
  useEffect(() => {
    setNotesMaj(notesDepuisDerniereVersion(VERSION));
  }, []);

  // Liens de notes vers une règle (« [[sort:Slow|Lenteur]] ») : la palette s'ouvre sur sa fiche.
  useEffect(() => {
    const ouvrir = (e: Event) => {
      const d = (e as CustomEvent<DemandeLien>).detail;
      if (d?.cible) setPalette(d.cible);
    };
    window.addEventListener(EVENEMENT_REGLE, ouvrir);
    return () => window.removeEventListener(EVENEMENT_REGLE, ouvrir);
  }, []);

  // Raccourcis : Ctrl+K (palette, partout), Alt+N (notes), Alt+1…5 (pages favorites),
  // Ctrl+Z / Ctrl+Y (hors des champs de saisie)
  useEffect(() => {
    const clavier = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPalette((v) => (v === null ? "" : null));
        return;
      }
      if (e.altKey && !e.ctrlKey && e.key.toLowerCase() === "t") {
        e.preventDefault();
        setModeTable((v) => {
          if (!v) setPage("aventure");
          return !v;
        });
        return;
      }
      if (e.altKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setPanneauNotes((v) => !v);
        return;
      }
      if (e.altKey && !e.ctrlKey && /^[1-6]$/.test(e.key)) {
        e.preventDefault();
        allerEspace(ESPACES[Number(e.key) - 1].id);
        return;
      }
      const cible = e.target as HTMLElement | null;
      if (e.key === "F1") {
        e.preventDefault();
        setAide(true);
        return;
      }
      if (cible && ["INPUT", "TEXTAREA", "SELECT"].includes(cible.tagName)) return;
      if (e.key === "?" && !e.ctrlKey && !e.altKey) {
        e.preventDefault();
        setAide(true);
        return;
      }
      if (!(e.ctrlKey || e.metaKey)) return;
      const k = e.key.toLowerCase();
      if (k === "z" && !e.shiftKey) {
        e.preventDefault();
        agir(api.annuler());
      } else if (k === "y" || (k === "z" && e.shiftKey)) {
        e.preventDefault();
        agir(api.retablir());
      }
    };
    window.addEventListener("keydown", clavier);
    return () => window.removeEventListener("keydown", clavier);
  }, [agir, allerEspace, setPage]);

  const fermerPalette = useCallback(() => setPalette(null), []);

  if (!etat)
    return (
      <div className="coquille chargement-app" role="status">
        <span className="palette-attente" aria-hidden="true" /> Ouverture de la campagne…
      </div>
    );

  const entete = etat.entete;
  const pastilles = new Map(entete?.pastilles ?? []);
  const outils: Outils = { agir, aller: setPage, version, etat };
  const pageActive: Page = entete ? page : "campagnes";
  const bloque = etat.combatEnCours;
  const actionsPalette: ActionPalette[] = entete
    ? [
        { id: "jour", titre: "Jour suivant", sous: "Avancer d'un jour", icone: "suivant", desactivee: bloque, executer: () => agir(api.avancer(1)) },
        { id: "semaine", titre: "Avancer de 7 jours", icone: "calendrier", desactivee: bloque, executer: () => agir(api.avancer(7)) },
        { id: "mois", titre: "Avancer de 30 jours", icone: "calendrier", desactivee: bloque, executer: () => agir(api.avancer(30)) },
        { id: "annuler", titre: entete.derniereAction ? `Annuler : ${entete.derniereAction}` : "Annuler", raccourci: "Ctrl+Z", icone: "annuler", desactivee: !entete.peutAnnuler || bloque, executer: () => agir(api.annuler()) },
        { id: "retablir", titre: "Rétablir", raccourci: "Ctrl+Y", icone: "retablir", desactivee: !entete.peutRetablir || bloque, executer: () => agir(api.retablir()) },
        { id: "notes", titre: panneauNotes ? "Fermer le panneau de notes" : "Ouvrir le panneau de notes", raccourci: "Alt+N", icone: "notes", executer: () => setPanneauNotes((v) => !v) },
        { id: "simuler", titre: "Simuler (essayer sans enregistrer)", icone: "fiole", desactivee: !!etat.simulation, executer: () => agir(api.simulation("demarrer")) },
        { id: "groupe", titre: groupeVisible ? "Masquer le bandeau du groupe" : "Afficher le bandeau du groupe", sous: "PV, CA et états des PJ en aventure, sur toutes les pages", icone: "personnages", executer: () => setGroupeVisible(!groupeVisible) },
        { id: "aide", titre: "Raccourcis clavier", raccourci: "?", icone: "parametres", executer: () => setAide(true) },
        { id: "tour-gestion", titre: "Tour de gestion (intermède, pas à pas)", sous: "Temps, recettes, chantiers, alertes, résumé", icone: "localites", executer: () => setTourGestion(true) },
        { id: "mode-table", titre: modeTable ? "Quitter le mode table" : "Mode table (aventure en grand, sans barres)", raccourci: "Alt+T", icone: "aventure", executer: () => { if (!modeTable) setPage("aventure"); setModeTable(!modeTable); } },
        { id: "plein-ecran", titre: "Plein écran", raccourci: "F11", icone: "parametres", executer: () => api.basculerPleinEcran() },
      ]
    : [];

  // Outils du jour (recherche, date, notes, annuler, rétablir, simulation, temps) : communs aux deux dispositions.
  const outilsBarre = entete && (
    <>
          <button
            className="bouton bouton-recherche"
            title="Chercher une page, un personnage, une note ou une règle du livre (Ctrl+K)"
            onClick={() => setPalette("")}
          >
            {icones.recherche({})} <span className="masquable">Rechercher…</span>
            <kbd className="masquable">Ctrl K</kbd>
          </button>
          <div className="date" title={`Jour ${entete.jour} de la campagne`}>
            {icones.calendrier({ taille: 18 })}
            <strong>{entete.date}</strong>
            <span className="jour-campagne">jour {entete.jour}</span>
          </div>
          <button
            className={"bouton" + (panneauNotes ? " principal" : "")}
            aria-pressed={panneauNotes}
            title="Notes de la partie (Alt+N)"
            onClick={() => setPanneauNotes((v) => !v)}
          >
            {icones.notes({})} <span className="masquable">Notes</span>
          </button>
          <button
            className="bouton icone"
            aria-label="Annuler"
            title={entete.derniereAction ? `Annuler : ${entete.derniereAction} (Ctrl+Z)` : "Rien à annuler"}
            disabled={!entete.peutAnnuler || etat.combatEnCours}
            onClick={() => agir(api.annuler())}
          >
            {icones.annuler({})}
          </button>
          <button
            className="bouton icone"
            aria-label="Rétablir"
            title="Rétablir (Ctrl+Y)"
            disabled={!entete.peutRetablir || etat.combatEnCours}
            onClick={() => agir(api.retablir())}
          >
            {icones.retablir({})}
          </button>
          {!etat.simulation && (
            <button
              className="bouton"
              title="Essayer des actions sur une copie de la campagne, puis les abandonner ou les garder"
              onClick={() => agir(api.simulation("demarrer"))}
            >
              {icones.fiole({})} <span className="masquable">Simuler</span>
            </button>
          )}
          <div className="groupe-boutons">
            <button className="bouton" disabled={etat.combatEnCours} onClick={() => agir(api.avancer(7))}>+7 j</button>
            <button className="bouton" disabled={etat.combatEnCours} onClick={() => agir(api.avancer(30))}>+30 j</button>
          </div>
          <button className="bouton principal" disabled={etat.combatEnCours} onClick={() => agir(api.avancer(1))}>
            {icones.suivant({})} Jour suivant
          </button>
    </>
  );
  // téléphone : toujours le menu en tiroir, la barre des espaces est trop large
  const espaces = disposition === "espaces" && !window.matchMedia("(max-width: 700px)").matches;

  return (
    <div className={"coquille" + (menuOuvert ? " menu-ouvert" : "") + (espaces ? " disposition-espaces" : "") + (modeTable && pageActive === "aventure" ? " mode-table" : "") + (tourGestion && entete ? " avec-tour" : "")}>
      <div className="voile-menu" onClick={() => setMenuOuvert(false)} />
      {!espaces && (
      <nav className="navigation" aria-label="Navigation principale">
        <div className="marque">
          <div className="marque-logo">
            <svg width="46" height="46" viewBox="0 0 48 48" aria-hidden="true">
              <path d="M24 2 L25.9 19.4 L33.2 14.8 L28.6 22.1 L46 24 L28.6 25.9 L33.2 33.2 L25.9 28.6 L24 46 L22.1 28.6 L14.8 33.2 L19.4 25.9 L2 24 L19.4 22.1 L14.8 14.8 L22.1 19.4 Z" fill="currentColor" />
              <circle cx="24" cy="24" r="3" fill="var(--panneau)" />
            </svg>
          </div>
          <div className="marque-texte">
            <div className="marque-nom">Gestion Pathfinder</div>
            <div className="marque-sous">Guide de campagne</div>
          </div>
        </div>
        {NAVIGATION.map((g) => (
          <div className="groupe-nav" key={g.titre}>
            <div className="groupe-nav-titre">{g.titre}</div>
            {g.pages.map(([id, nom]) => (
              <button
                key={id}
                className={"lien-nav" + (pageActive === id ? " actif" : "")}
                onClick={() => setPage(id)}
                disabled={!entete && id !== "campagnes"}
                aria-current={pageActive === id ? "page" : undefined}
                title={nom}
              >
                {icones[id]({ taille: 18 })}
                <span className="libelle">{nom}</span>
                {pastilles.get(id) && <span className="pastille">{pastilles.get(id)}</span>}
              </button>
            ))}
          </div>
        ))}
      </nav>
      )}

      <div className="zone-principale">
        {espaces ? (
          <BarreEspaces
            pageActive={pageActive}
            aller={setPage}
            allerEspace={allerEspace}
            campagne={entete?.campagne ?? null}
            pastilles={pastilles}
            outils={outilsBarre}
          />
        ) : (
        <header className="barre-haut">
          <button className="bouton icone bouton-menu" aria-label="Menu" onClick={() => setMenuOuvert(true)}>
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
              <path d="M4 6h16M4 12h16M4 18h16" />
            </svg>
          </button>
          <div className="campagne">
            <small>Campagne</small>
            <strong>{entete?.campagne ?? "Aucune campagne ouverte"}</strong>
          </div>
          {outilsBarre}
        </header>
        )}

        {etat.combatEnCours && (
          <div className="bandeau-simulation" role="status">
            <strong>COMBAT EN COURS</strong>
            <span>Le reste de la campagne est verrouillé jusqu'à la fin du combat (validation ou abandon).</span>
            <span className="espace" />
            <button className="bouton principal" onClick={() => setPage("aventure")}>Retourner au combat</button>
          </div>
        )}

        {entete && entete.anomalies.length > 0 && (
          <details className="bandeau-anomalies" role="alert">
            <summary>
              <strong>Attention :</strong> {entete.anomalies.length} événement(s) de l'historique n'ont pas pu être rejoués à
              l'ouverture et sont ignorés. Cliquer pour le détail.
            </summary>
            <p className="doux">
              Cela arrive si le fichier de campagne a été modifié à la main ou si une donnée du livre a été corrigée depuis.
              Le reste de la campagne est intact ; « Annuler » permet de revenir avant l'événement concerné.
            </p>
            <ul>
              {entete.anomalies.map((a) => (
                <li key={a}>{a}</li>
              ))}
            </ul>
          </details>
        )}

        {entete && groupeVisible && pageActive !== "aventure" && pageActive !== "accueil" && (
          <BandeauGroupe outils={outils} onMasquer={() => setGroupeVisible(false)} />
        )}

        {etat.simulation && (
          <div className="bandeau-simulation" role="status">
            <strong>MODE SIMULATION</strong>
            <span>
              Rien n'est enregistré. {etat.simulation[0]} action(s) et {etat.simulation[1]} jour(s) d'avance sur la
              campagne réelle.
            </span>
            <span className="espace" />
            <button className="bouton" onClick={() => agir(api.simulation("abandonner"))}>Abandonner</button>
            <button className="bouton principal" onClick={() => agir(api.simulation("garder"))}>Garder la simulation</button>
          </div>
        )}

        {maj && (
          <div className="doux" role="status" style={{ padding: "6px 12px" }}>
            Version {maj.version} disponible.{" "}
            {progressionMaj ? (
              <BarreProgression p={progressionMaj} />
            ) : (
              <>
                <button
                  className="bouton principal"
                  onClick={() => {
                    setProgressionMaj({ recu: 0, total: null, fini: false });
                    maj.installer(setProgressionMaj).catch((erreur) => {
                      setProgressionMaj(null);
                      notifier("erreur", `Échec de la mise à jour : ${messageErreur(erreur)}`);
                    });
                  }}
                >
                  Mettre à jour
                </button>{" "}
                <button className="bouton discret" onClick={() => setMaj(null)}>
                  Masquer
                </button>
              </>
            )}
          </div>
        )}
        {notesMaj.length > 0 && (
          <div className="maj-voile" role="dialog" aria-modal="true" aria-label="Nouveautés de la mise à jour">
            <div className="maj-fenetre carte">
              <h2>Mise à jour installée : version {VERSION}</h2>
              {notesMaj.map((n) => (
                <section key={n.version}>
                  <h3>Version {n.version}</h3>
                  <ul>
                    {n.changements.map((c) => (
                      <li key={c}>{c}</li>
                    ))}
                  </ul>
                </section>
              ))}
              <button className="bouton principal" onClick={() => setNotesMaj([])}>
                Fermer
              </button>
            </div>
          </div>
        )}
        <main className="contenu">
          <motion.div
            key={pageActive}
            className="transition-page"
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.16, ease: "easeOut" }}
          >
          <LimiteErreur cle={pageActive}>
          {pageActive === "accueil" && <Accueil outils={outils} allerEspace={allerEspace} />}
          {pageActive === "adversaires" && <Adversaires outils={outils} />}
          {pageActive === "magie" && <ArbitreMagie outils={outils} />}
          {pageActive === "tableau" && <Tableau outils={outils} />}
          {pageActive === "statistiques" && <Statistiques outils={outils} />}
          {pageActive === "organigramme" && <Organigramme />}
          {pageActive === "aventure" && <Aventure outils={outils} />}
          {pageActive === "campagnes" && <Campagnes outils={outils} />}
          {pageActive === "localites" && <Localites outils={outils} />}
          {pageActive === "personnages" && <Personnages outils={outils} />}
          {pageActive === "inventaire" && <Inventaire outils={outils} />}
          {pageActive === "notes" && <Notes outils={outils} />}
          {pageActive === "batiments" && <Batiments outils={outils} />}
          {pageActive === "organisations" && <Organisations outils={outils} />}
          {pageActive === "gestionnaires" && <Gestionnaires outils={outils} />}
          {pageActive === "biens" && <Biens outils={outils} />}
          {pageActive === "carte" && <Carte outils={outils} />}
          {pageActive === "historique" && <Historique outils={outils} />}
          {pageActive === "points" && <Points outils={outils} />}
          {pageActive === "referentiel" && <Referentiel outils={outils} />}
          {pageActive === "parametres" && <Parametres outils={outils} />}
          {pageActive === "modeles" && <Modeles outils={outils} />}
          {pageActive === "recettes" && <Recettes outils={outils} />}
          {!["accueil", "adversaires", "magie", "tableau", "statistiques", "aventure", "campagnes", "localites", "organigramme", "personnages", "inventaire", "notes", "batiments", "recettes", "organisations", "gestionnaires", "biens", "carte", "historique", "points", "parametres", "referentiel", "modeles"].includes(pageActive) && <EnAttente nom={NOMS_PAGES[pageActive]} />}
          </LimiteErreur>
          </motion.div>
        </main>
      </div>

      {panneauNotes && entete && <PanneauNotes outils={outils} onFermer={() => setPanneauNotes(false)} />}

      {palette !== null && (
        <Palette
          key={palette}
          outils={outils}
          pages={NAVIGATION.flatMap((g) => g.pages).filter(([id]) => entete || id === "campagnes")}
          actions={actionsPalette}
          requeteInitiale={palette}
          onFermer={fermerPalette}
        />
      )}
      <HoteConfirmation />
      {aide && <AideRaccourcis onFermer={() => setAide(false)} />}
      {tourGestion && entete && <TourGestion outils={outils} onFermer={() => setTourGestion(false)} />}
      {pageActive === "aventure" && entete && (
        <button
          type="button"
          className={"bouton bascule-mode-table" + (modeTable ? " principal" : "")}
          onClick={() => setModeTable((v) => !v)}
          title="Mode table : l'aventure en grand, sans barres (Alt+T)"
        >
          {modeTable ? "Quitter le mode table" : "Mode table"} <kbd>Alt T</kbd>
        </button>
      )}

      <div className="notifications" aria-live="polite">
        {notifs.map((n) => (
          <div key={n.id} className={"notification " + n.genre}>
            <span className="point" />
            <span className="texte">{n.texte}</span>
            <button aria-label="Fermer" onClick={() => setNotifs((x) => x.filter((y) => y.id !== n.id))}>
              {icones.fermer({ taille: 16 })}
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
