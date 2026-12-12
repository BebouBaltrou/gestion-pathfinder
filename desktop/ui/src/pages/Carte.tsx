import "../carte.css";
import { useEffect, useMemo, useState } from "react";
import type { Outils } from "../App";
import { api, CarteLocalite, CartePersonnage, TableauDeBord } from "../api";
import { NIVEAUX, NiveauId, nettoyer, urlCarte } from "../carte-donnees";
import { VILLES } from "../carte-villes";
import { CarteHorsLigne, type VueHorsLigne } from "../composants/CarteHorsLigne";

const CLE_LIENS = "gestion-pathfinder.carte.liens";

function lireLiens(): Record<string, string> {
  try {
    return JSON.parse(window.localStorage.getItem(CLE_LIENS) ?? "{}");
  } catch {
    return {};
  }
}

export function Carte({ outils }: { outils: Outils }) {
  const [t, setT] = useState<TableauDeBord | null>(null);
  const [choisie, setChoisie] = useState<string | null>(null);
  const [niveau, setNiveau] = useState<NiveauId>("region");
  const [liens, setLiens] = useState<Record<string, string>>(lireLiens);
  const [enLigne, setEnLigne] = useState(navigator.onLine);
  const [vue, setVue] = useState<VueHorsLigne>("varisie");

  useEffect(() => {
    api.tableauDeBord().then(setT);
  }, [outils.version]);
  useEffect(() => {
    const m = () => setEnLigne(navigator.onLine);
    window.addEventListener("online", m);
    window.addEventListener("offline", m);
    return () => {
      window.removeEventListener("online", m);
      window.removeEventListener("offline", m);
    };
  }, []);

  const localites = t?.localites ?? [];
  const ville = (nom: string) => {
    const voulu = nettoyer(liens[nom] ?? nom);
    return VILLES.find((v) => nettoyer(v[0]) === voulu);
  };
  const active = localites.find((l) => l.nom === choisie) ?? localites[0] ?? null;
  const v = active ? ville(active.nom) : undefined;
  const zoom = NIVEAUX.find((n) => n.id === niveau)!.zoom;
  const src = niveau === "monde" || !v ? urlCarte(0.58, 0, 0) : urlCarte(zoom, v[1], v[2]);

  const associer = (nom: string, cible: string) => {
    const l = { ...liens, [nom]: cible };
    setLiens(l);
    try {
      window.localStorage.setItem(CLE_LIENS, JSON.stringify(l));
    } catch {
      /* gardé jusqu'à la fermeture */
    }
  };

  return (
    <div className="page carte-page">
      <div className="carte-entete">
        <nav className="carte-fil" aria-label="Niveau de zoom">
          {NIVEAUX.map((n) => (
            <button key={n.id} className={"bouton" + (niveau === n.id ? " actif" : "")} onClick={() => {
                setNiveau(n.id);
                setVue(n.id === "monde" ? "monde" : "varisie");
              }}>{n.nom}</button>
          ))}
        </nav>
        <span className="carte-note">
          {enLigne
            ? "Ci-dessous, la carte enregistrée (sans Internet). La vraie carte, avec toutes les villes et un zoom infini, s'ouvre en grand."
            : "Hors ligne : la carte enregistrée reste disponible. La vraie carte reviendra avec la connexion."}
        </span>
        <button
          className="bouton principal"
          disabled={!enLigne}
          onClick={() => api.ouvrirCarte(src).catch(() => undefined)}
          title="La vraie carte de PathfinderWiki, dans une fenêtre à part (connexion internet nécessaire)"
        >
          Ouvrir la vraie carte en grand
        </button>
      </div>
      <div className="carte-grille">
        <div className="carte-cadre">
          <CarteHorsLigne vue={vue} onVue={setVue} />
        </div>
        <aside className="carte-lateral">
          <h3>Nos localités</h3>
          {localites.length === 0 && <p className="carte-lieu">Aucune localité dans la campagne pour l'instant.</p>}
          <div className="carte-liste">
            {localites.map((l) => (
              <button key={l.id} className={"bouton" + (active?.id === l.id ? " actif" : "")} onClick={() => { setChoisie(l.nom); setNiveau(niveau === "monde" ? "region" : niveau); }}>
                {l.nom}{!ville(l.nom) && " ⚠"}
              </button>
            ))}
          </div>
          {active && (
            <Fiche
              carte={active}
              ville={v}
              personnages={(t?.personnages ?? []).filter((p) => p.lieu && nettoyer(p.lieu) === nettoyer(active.nom))}
              outils={outils}
              associer={(c) => associer(active.nom, c)}
            />
          )}
        </aside>
      </div>
      <p className="carte-note">
        Carte : <a href="https://map.pathfinderwiki.com/" target="_blank" rel="noreferrer">PathfinderWiki – Carte de Golarion</a> (projet pf-wikis, licence CC BY-NC-SA 4.0). Textes des lieux : PathfinderWiki, en anglais, avec lien vers l'article.
        Cette application utilise des marques et/ou des droits d'auteur de Paizo Inc., utilisés selon la Community Use Policy de Paizo (paizo.com/communityuse). Il nous est expressément interdit de faire payer l'accès à ce contenu. Elle n'est ni publiée, ni approuvée, ni spécifiquement agréée par Paizo.
      </p>
    </div>
  );
}

function Fiche({ carte, ville, personnages, outils, associer }: { carte: CarteLocalite; ville: [string, number, number, string, string] | undefined; personnages: CartePersonnage[]; outils: Outils; associer: (c: string) => void }) {
  const noms = useMemo(() => VILLES.map((x) => x[0]).sort(), []);
  const [saisie, setSaisie] = useState("");
  return (
    <section className="carte-fiche">
      <h2>{carte.nom}</h2>
      {ville ? (
        <>
          <p className="carte-lieu">{ville[3] || "Pas de texte pour ce lieu."}</p>
          {ville[4] && <a href={ville[4]} target="_blank" rel="noreferrer" className="carte-lien">Article complet sur PathfinderWiki</a>}
        </>
      ) : (
        <>
          <p className="carte-lieu">« {carte.nom} » n'est pas reconnue sur la carte. Choisissez la ville de la carte qui correspond :</p>
          <input list="carte-villes" value={saisie} onChange={(e) => setSaisie(e.target.value)} placeholder="Nom de la ville sur la carte" />
          <datalist id="carte-villes">{noms.map((n) => <option key={n} value={n} />)}</datalist>
          <button className="bouton" disabled={!noms.includes(saisie)} onClick={() => associer(saisie)}>Associer</button>
        </>
      )}
      <h3>Nos possessions ici</h3>
      <div className="carte-chiffres">
        <div><b>{carte.tresorerie.texte}</b><span>Trésorerie</span></div>
        <div><b>{carte.batiments}</b><span>Bâtiments</span></div>
        <div><b>{carte.organisations}</b><span>Organisations</span></div>
        <div><b>{carte.employes}</b><span>Employés</span></div>
      </div>
      <div className="carte-chiffres">
        {([["Marchandises", carte.capitaux.marchandises, "var(--marchandises)"], ["Influence", carte.capitaux.influence, "var(--influence)"], ["Travail", carte.capitaux.travail, "var(--travail)"], ["Magie", carte.capitaux.magie, "var(--magie)"]] as const).map(([n, x, c]) => (
          <div key={n}><b style={{ color: c }}>{x}</b><span>{n}</span></div>
        ))}
      </div>
      {carte.batimentsAffiches.length > 0 && (
        <div className="carte-quartier" aria-label="Bâtiments">
          {carte.batimentsAffiches.map((b) => <div key={b.nom} className={"carte-batiment" + (b.favori ? " favori" : "")} title={b.valeur.texte}>{b.nom}</div>)}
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
    </section>
  );
}
