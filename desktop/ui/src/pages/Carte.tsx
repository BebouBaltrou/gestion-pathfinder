import "../carte.css";
import { useEffect, useMemo, useRef, useState } from "react";
import { motion } from "motion/react";
import type { Outils } from "../App";
import { api, CarteLocalite, CartePersonnage, TableauDeBord } from "../api";
import { LIEUX, LieuCarte, nettoyer, REGIONS, RegionCarte } from "../carte-donnees";

type Niveau = { type: "monde" } | { type: "region"; region: RegionCarte } | { type: "ville"; region: RegionCarte; nom: string };

const CLE_POS = "gestion-pathfinder.carte.positions";
const CLE_IMG = "gestion-pathfinder.carte.image.";

function lire<T>(cle: string, defaut: T): T {
  try {
    const v = window.localStorage.getItem(cle);
    return v ? (JSON.parse(v) as T) : defaut;
  } catch {
    return defaut;
  }
}
function ecrire(cle: string, v: unknown) {
  try {
    window.localStorage.setItem(cle, JSON.stringify(v));
  } catch {
    /* gardé jusqu'à la fermeture */
  }
}

/** Zoom à la molette et déplacement à la souris / au doigt sur un SVG. */
function useVue(l: number, h: number) {
  const [v, setV] = useState({ x: 0, y: 0, w: l, h });
  const glisse = useRef<{ px: number; py: number } | null>(null);
  const zoom = (f: number, cx = 0.5, cy = 0.5) =>
    setV((a) => {
      const w = Math.min(l, Math.max(l / 6, a.w * f));
      const hh = (w * h) / l;
      return { x: Math.max(0, Math.min(l - w, a.x + (a.w - w) * cx)), y: Math.max(0, Math.min(h - hh, a.y + (a.h - hh) * cy)), w, h: hh };
    });
  const props = {
    viewBox: `${v.x} ${v.y} ${v.w} ${v.h}`,
    onWheel: (e: React.WheelEvent<SVGSVGElement>) => {
      const r = e.currentTarget.getBoundingClientRect();
      zoom(e.deltaY > 0 ? 1.2 : 1 / 1.2, (e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height);
    },
    onPointerDown: (e: React.PointerEvent<SVGSVGElement>) => {
      glisse.current = { px: e.clientX, py: e.clientY };
    },
    onPointerMove: (e: React.PointerEvent<SVGSVGElement>) => {
      const g = glisse.current;
      if (!g || v.w >= l) return;
      const r = e.currentTarget.getBoundingClientRect();
      const dx = ((e.clientX - g.px) / r.width) * v.w;
      const dy = ((e.clientY - g.py) / r.height) * v.h;
      glisse.current = { px: e.clientX, py: e.clientY };
      setV((a) => ({ ...a, x: Math.max(0, Math.min(l - a.w, a.x - dx)), y: Math.max(0, Math.min(h - a.h, a.y - dy)) }));
    },
    onPointerUp: () => (glisse.current = null),
    onPointerLeave: () => (glisse.current = null),
  };
  return { props, zoom, reinit: () => setV({ x: 0, y: 0, w: l, h }), zoome: v.w < l };
}

function BoutonsZoom({ zoom, reinit }: { zoom: (f: number) => void; reinit: () => void }) {
  return (
    <div className="carte-zoom">
      <button className="bouton" onClick={() => zoom(1 / 1.5)} aria-label="Zoomer">+</button>
      <button className="bouton" onClick={() => zoom(1.5)} aria-label="Dézoomer">−</button>
      <button className="bouton" onClick={reinit}>Tout voir</button>
    </div>
  );
}

function FondMonde() {
  return (
    <g>
      <rect width="1000" height="600" className="mer" />
      <path className="terre" d="M60 40 C150 20 330 30 420 70 C470 110 450 190 400 240 C360 290 300 300 250 270 C200 250 120 230 80 170 C40 120 30 70 60 40Z" />
      <path className="terre" d="M330 330 C420 310 560 330 620 400 C660 470 620 560 540 570 C450 580 380 520 350 450 C330 400 310 350 330 330Z" />
      <path className="terre" d="M520 90 C620 50 780 60 840 130 C880 190 820 260 740 280 C660 300 580 290 540 240 C510 190 490 120 520 90Z" />
      <path className="terre" d="M850 200 C910 190 970 240 960 330 C950 400 890 430 850 380 C820 330 810 240 850 200Z" />
      <ellipse className="mer-interieure" cx="470" cy="300" rx="70" ry="28" />
      {[["Avistan", 240, 75], ["Garund", 470, 470], ["Casmaron", 680, 170], ["Tian Xia", 905, 300]].map(([n, x, y]) => (
        <text key={String(n)} x={x as number} y={y as number} className="carte-continent" textAnchor="middle">{n}</text>
      ))}
      <text x="470" y="345" className="carte-mer-nom" textAnchor="middle">Mer Intérieure</text>
      <text x="90" y="400" className="carte-mer-nom" textAnchor="middle">Océan Obsidien</text>
    </g>
  );
}

function FondVarisie() {
  return (
    <g>
      <rect width="1000" height="600" className="mer" />
      <path className="terre" d="M230 0 C250 60 200 120 240 170 C270 230 250 300 290 360 C320 420 380 470 480 520 C560 560 640 560 720 480 C800 420 780 330 760 270 C740 200 800 120 780 0Z" />
      <path className="mer bord-mer" d="M760 0 L1000 0 L1000 600 L700 600 C740 540 790 500 790 440 C790 380 740 330 740 270 C740 200 790 100 760 0Z" />
      <path className="montagne" d="M420 160 l30 -50 l30 50 l25 -40 l30 40 l30 -45 l35 45 Z" />
      <path className="montagne" d="M470 290 l30 -50 l30 50 Z" />
      <text x="140" y="200" className="carte-mer-nom" textAnchor="middle">Côte perdue</text>
      <text x="470" y="560" className="carte-mer-nom" textAnchor="middle">Golfe de Varisie</text>
      <text x="880" y="300" className="carte-mer-nom" textAnchor="middle">Baie des Conquérants</text>
      <text x="520" y="190" className="carte-sous-nom" textAnchor="middle">Plateau de Storval</text>
    </g>
  );
}

function FondImage({ niveau, l, h }: { niveau: string; l: number; h: number }) {
  const img = lire<string | null>(CLE_IMG + niveau, null);
  return img ? <image href={img} x="0" y="0" width={l} height={h} preserveAspectRatio="xMidYMid slice" /> : null;
}

function Epingle({ x, y, nom, accent, onClick }: { x: number; y: number; nom: string; accent: boolean; onClick: () => void }) {
  return (
    <g className={"carte-epingle" + (accent ? " joue" : "")} transform={`translate(${x} ${y})`} onClick={onClick} role="button" tabIndex={0}
       onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && onClick()} onPointerDown={(e) => e.stopPropagation()}>
      <circle r="30" className="zone" />
      <circle r={accent ? 14 : 10} />
      <circle r="4" className="coeur" />
      <text y="-20" textAnchor="middle">{nom}</text>
    </g>
  );
}

export function Carte({ outils }: { outils: Outils }) {
  const [t, setT] = useState<TableauDeBord | null>(null);
  const [niveau, setNiveau] = useState<Niveau>({ type: "monde" });
  const [positions, setPositions] = useState<Record<string, [number, number]>>(() => lire(CLE_POS, {}));
  const [aPlacer, setAPlacer] = useState<string | null>(null);
  const vue = useVue(1000, 600);

  useEffect(() => {
    api.tableauDeBord().then(setT);
  }, [outils.version]);

  const localites = t?.localites ?? [];
  const connue = (nom: string) => LIEUX.find((l) => nettoyer(l.nom) === nettoyer(nom));
  const carteDe = (nom: string) => localites.find((l) => nettoyer(l.nom) === nettoyer(nom));
  const position = (nom: string): [number, number] | null => positions[nom] ?? (connue(nom) ? [connue(nom)!.x, connue(nom)!.y] : null);

  const aller = (n: Niveau) => {
    setNiveau(n);
    setAPlacer(null);
    vue.reinit();
  };

  const importer = (cle: string, f: File | undefined) => {
    if (!f) return;
    const r = new FileReader();
    r.onload = () => {
      ecrire(CLE_IMG + cle, r.result);
      setPositions((p) => ({ ...p }));
    };
    r.readAsDataURL(f);
  };

  const fil = (
    <nav className="carte-fil" aria-label="Niveau de zoom">
      <button className={niveau.type === "monde" ? "actif" : ""} onClick={() => aller({ type: "monde" })}>Golarion</button>
      {niveau.type !== "monde" && <> › <button className={niveau.type === "region" ? "actif" : ""} onClick={() => aller({ type: "region", region: niveau.region })}>{niveau.region.nom}</button></>}
      {niveau.type === "ville" && <> › <span className="actif">{niveau.nom}</span></>}
    </nav>
  );

  if (niveau.type === "ville") {
    const lieu = connue(niveau.nom);
    return (
      <div className="page carte-page">
        <div className="carte-entete">{fil}</div>
        <Ville nom={niveau.nom} lieu={lieu} carte={carteDe(niveau.nom)} personnages={(t?.personnages ?? []).filter((p) => p.lieu && nettoyer(p.lieu) === nettoyer(niveau.nom))} outils={outils} />
      </div>
    );
  }

  const enRegion = niveau.type === "region";
  const lieux = enRegion ? LIEUX.filter((l) => l.region === niveau.region.id) : [];
  // Localités de la campagne qui ont une position sur cette région (connue ou choisie à la main).
  const epingles = enRegion
    ? localites.map((l) => ({ l, p: position(l.nom) })).filter((e): e is { l: CarteLocalite; p: [number, number] } => !!e.p && (!connue(e.l.nom) || connue(e.l.nom)!.region === niveau.region.id))
    : [];
  const nonPlacees = enRegion ? localites.filter((l) => !position(l.nom)) : [];
  const cle = enRegion ? niveau.region.id : "monde";

  return (
    <div className="page carte-page">
      <div className="carte-entete">
        {fil}
        <label className="bouton carte-import">
          Importer ma propre carte
          <input type="file" accept="image/*" hidden onChange={(e) => importer(cle, e.target.files?.[0])} />
        </label>
        {lire<string | null>(CLE_IMG + cle, null) && <button className="bouton" onClick={() => { window.localStorage.removeItem(CLE_IMG + cle); setPositions((p) => ({ ...p })); }}>Retirer mon image</button>}
      </div>
      <p className="carte-note">
        Dessin original et schématique (positions approximatives). Les cartes officielles de Golarion sont protégées par Paizo : importez la vôtre si vous en avez une pour votre usage personnel.
      </p>
      {aPlacer && <p className="carte-note carte-astuce">Touchez la carte pour placer « {aPlacer} ».</p>}
      <motion.div key={cle} className="carte-cadre" initial={{ opacity: 0, scale: enRegion ? 0.7 : 1 }} animate={{ opacity: 1, scale: 1 }} transition={{ duration: 0.3 }}>
        <BoutonsZoom zoom={vue.zoom} reinit={vue.reinit} />
        <svg className="carte-svg" {...vue.props} role="img" aria-label={enRegion ? `Carte de ${niveau.region.nom}` : "Carte du monde de Golarion"}
             onClick={(e) => {
               if (!aPlacer) return;
               const r = e.currentTarget.getBoundingClientRect();
               const vb = e.currentTarget.viewBox.baseVal;
               const p: Record<string, [number, number]> = { ...positions, [aPlacer]: [vb.x + ((e.clientX - r.left) / r.width) * vb.width, vb.y + ((e.clientY - r.top) / r.height) * vb.height] };
               setPositions(p);
               ecrire(CLE_POS, p);
               setAPlacer(null);
             }}>
          {enRegion ? <FondVarisie /> : <FondMonde />}
          <FondImage niveau={cle} l={1000} h={600} />
          {!enRegion && REGIONS.map((r) => (
            <Epingle key={r.id} x={r.x} y={r.y} nom={r.nom} accent={false} onClick={() => (r.disponible ? aller({ type: "region", region: r }) : outils.agir(Promise.resolve({ ok: true, alerte: false, message: `${r.nom} : région pas encore dessinée.` })))} />
          ))}
          {enRegion && lieux.filter((l) => !carteDe(l.nom)).map((l) => <Epingle key={l.nom} x={l.x} y={l.y} nom={l.nom} accent={false} onClick={() => aller({ type: "ville", region: niveau.region, nom: l.nom })} />)}
          {enRegion && epingles.map(({ l, p }) => <Epingle key={l.id} x={p[0]} y={p[1]} nom={l.nom} accent onClick={() => aller({ type: "ville", region: niveau.region, nom: l.nom })} />)}
        </svg>
      </motion.div>
      <div className="carte-legende">
        <span><i className="pastille joue" /> Localité de la campagne</span>
        <span><i className="pastille" /> Lieu connu</span>
        {!enRegion && <span>Touchez une région pour zoomer ; molette ou boutons pour zoomer dans la carte.</span>}
      </div>
      {enRegion && nonPlacees.length > 0 && (
        <div className="carte-nonplacees">
          <b>Localités sans position sur la carte</b>
          {nonPlacees.map((l) => (
            <button key={l.id} className="bouton" onClick={() => setAPlacer(l.nom)}>Placer {l.nom}</button>
          ))}
        </div>
      )}
    </div>
  );
}

function Ville({ nom, lieu, carte, personnages, outils }: { nom: string; lieu: LieuCarte | undefined; carte: CarteLocalite | undefined; personnages: CartePersonnage[]; outils: Outils }) {
  const quartiers = useMemo(() => carte?.batimentsAffiches ?? [], [carte]);
  return (
    <div className="carte-ville">
      <section className="carte-fiche">
        <h2>{nom}</h2>
        <p className="carte-lieu">{lieu ? lieu.resume : "Aucune information de lieu enregistrée pour cette localité."}</p>
        {lieu && <p className="carte-confirmer">Repère à confirmer : texte non tiré d'un livre de règles de la campagne.</p>}
      </section>
      <section className="carte-fiche">
        <h3>Nos possessions ici</h3>
        {!carte ? (
          <p className="carte-lieu">Cette ville n'est pas (encore) une localité de la campagne. <button className="bouton" onClick={() => outils.aller("localites")}>Créer une localité</button></p>
        ) : (
          <>
            <div className="carte-chiffres">
              <div><b>{carte.tresorerie.texte}</b><span>Trésorerie</span></div>
              <div><b>{carte.batiments}</b><span>Bâtiments</span></div>
              <div><b>{carte.organisations}</b><span>Organisations</span></div>
              <div><b>{carte.employes}</b><span>Employés</span></div>
            </div>
            <div className="carte-chiffres">
              {([["Marchandises", carte.capitaux.marchandises, "var(--marchandises)"], ["Influence", carte.capitaux.influence, "var(--influence)"], ["Travail", carte.capitaux.travail, "var(--travail)"], ["Magie", carte.capitaux.magie, "var(--magie)"]] as const).map(([n, v, c]) => (
                <div key={n}><b style={{ color: c }}>{v}</b><span>{n}</span></div>
              ))}
            </div>
            {quartiers.length > 0 && (
              <div className="carte-quartier" aria-label="Bâtiments">
                {quartiers.map((b) => <div key={b.nom} className={"carte-batiment" + (b.favori ? " favori" : "")} title={b.valeur.texte}>{b.nom}</div>)}
                {carte.batimentsMasques > 0 && <div className="carte-batiment">+ {carte.batimentsMasques}</div>}
              </div>
            )}
            {carte.organisationsAffiches.length > 0 && <p><b>Organisations :</b> {carte.organisationsAffiches.join(", ")}</p>}
            {carte.gestionnaireTete && <p><b>Gestionnaire en tête :</b> {carte.gestionnaireTete}</p>}
            {carte.presents.length > 0 && <p><b>Présents :</b> {carte.presents.join(", ")}</p>}
            {carte.enRoute.length > 0 && <p><b>En route :</b> {carte.enRoute.join(", ")}</p>}
            {personnages.length > 0 && <p><b>Personnages sur place :</b> {personnages.map((p) => `${p.nom} (${p.compte.texte})`).join(", ")}</p>}
            {carte.recettesEnAttente > 0 && <p><b>{carte.recettesEnAttente}</b> recette(s) en attente. <button className="bouton" onClick={() => outils.aller("recettes")}>Voir</button></p>}
            <button className="bouton" onClick={() => outils.aller("localites")}>Ouvrir la fiche de la localité</button>
          </>
        )}
      </section>
    </div>
  );
}
