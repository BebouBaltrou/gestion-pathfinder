// Adversaires en saisie libre : le MJ donne les valeurs (PV, CA, RM, initiative), l'application ne fait que
// les suivre. Aucune règle de monstre n'est utilisée (le Bestiaire est hors périmètre). Les adversaires sont
// gardés sur cet ordinateur, par campagne, et ne passent pas par l'historique (choix de la version test).

import { useEffect, useState } from "react";
import type { Outils } from "../App";
import { confirmer } from "../composants/Confirmation";
import { lancer } from "../des";

export type Adversaire = {
  id: number;
  nom: string;
  pvMax: number;
  pv: number;
  ca: number | null;
  rm: number | null;
  initiative: number | null;
  etats: string;
  notes: string;
};

const cle = (campagne: string) => `gestion-pathfinder.adversaires.${campagne}`;

export function lireAdversaires(campagne: string): Adversaire[] {
  try {
    return JSON.parse(window.localStorage.getItem(cle(campagne)) ?? "[]") as Adversaire[];
  } catch {
    return [];
  }
}

const nombre = (t: string): number | null => (t.trim() === "" || Number.isNaN(Number(t)) ? null : Math.trunc(Number(t)));

export function Adversaires({ outils }: { outils: Outils }) {
  const campagne = outils.etat.entete?.campagne ?? "";
  const [liste, setListe] = useState<Adversaire[]>(() => lireAdversaires(campagne));
  const [nom, setNom] = useState("");
  const [pv, setPv] = useState("");
  const [ca, setCa] = useState("");
  const [rm, setRm] = useState("");
  const [init, setInit] = useState("");
  const [combien, setCombien] = useState("1");
  const [montants, setMontants] = useState<Record<number, string>>({});

  useEffect(() => setListe(lireAdversaires(campagne)), [campagne]);
  const enregistrer = (l: Adversaire[]) => {
    setListe(l);
    try {
      window.localStorage.setItem(cle(campagne), JSON.stringify(l));
    } catch {
      /* sans stockage, la liste ne dure que jusqu'à la fermeture */
    }
  };
  const modifier = (id: number, m: Partial<Adversaire>) => enregistrer(liste.map((a) => (a.id === id ? { ...a, ...m } : a)));

  const ajouter = () => {
    const pvMax = Math.max(1, nombre(pv) ?? 1);
    const n = Math.max(1, Math.min(20, nombre(combien) ?? 1));
    const base = Math.max(0, ...liste.map((a) => a.id)) + 1;
    const nouveaux: Adversaire[] = Array.from({ length: n }, (_, i) => ({
      id: base + i,
      nom: n > 1 ? `${nom.trim()} ${i + 1}` : nom.trim(),
      pvMax,
      pv: pvMax,
      ca: nombre(ca),
      rm: nombre(rm),
      initiative: nombre(init),
      etats: "",
      notes: "",
    }));
    enregistrer([...liste, ...nouveaux]);
    setNom("");
  };

  // « 7 », « -7 » ou une expression de dés « 2d6+3 »
  const valeur = (t: string): number | null => {
    const brut = nombre(t);
    if (brut !== null) return Math.abs(brut);
    return lancer(t)?.total ?? null;
  };
  const appliquer = (a: Adversaire, signe: -1 | 1) => {
    const v = valeur(montants[a.id] ?? "");
    if (v === null) return;
    modifier(a.id, { pv: Math.min(a.pvMax, a.pv + signe * v) });
    setMontants((m) => ({ ...m, [a.id]: "" }));
  };

  const tries = [...liste].sort((a, b) => (b.initiative ?? -99) - (a.initiative ?? -99));

  return (
    <div className="page adversaires">
      <div className="titre-page">
        <h1>Adversaires</h1>
        <p>
          Suivi libre des ennemis d'une rencontre : vous saisissez les valeurs données par le MJ, l'application suit les points
          de vie. Aucune règle de monstre n'est calculée. Gardé sur cet ordinateur pour la campagne « {campagne} ».
        </p>
      </div>

      <section className="carte adversaires-ajout">
        <h2>Ajouter</h2>
        <form
          className="adversaires-formulaire"
          onSubmit={(e) => {
            e.preventDefault();
            if (nom.trim()) ajouter();
          }}
        >
          <label>Nom<input value={nom} onChange={(e) => setNom(e.target.value)} placeholder="Gobelin" /></label>
          <label>PV max<input value={pv} onChange={(e) => setPv(e.target.value)} inputMode="numeric" placeholder="6" /></label>
          <label>CA<input value={ca} onChange={(e) => setCa(e.target.value)} inputMode="numeric" placeholder="16" /></label>
          <label>RM<input value={rm} onChange={(e) => setRm(e.target.value)} inputMode="numeric" placeholder="—" /></label>
          <label>Initiative<input value={init} onChange={(e) => setInit(e.target.value)} inputMode="numeric" placeholder="—" /></label>
          <label>Nombre<input value={combien} onChange={(e) => setCombien(e.target.value)} inputMode="numeric" /></label>
          <button className="bouton principal" type="submit" disabled={!nom.trim()}>
            Ajouter
          </button>
        </form>
      </section>

      {liste.length === 0 && <p className="doux">Aucun adversaire pour l'instant.</p>}

      <div className="adversaires-grille">
        {tries.map((a) => {
          const pct = Math.max(0, Math.min(100, (a.pv / Math.max(1, a.pvMax)) * 100));
          const hors = a.pv <= 0;
          return (
            <article key={a.id} className={"carte adversaire" + (hors ? " hors" : "")}>
              <header>
                <input className="adversaire-nom" value={a.nom} onChange={(e) => modifier(a.id, { nom: e.target.value })} aria-label="Nom" />
                {a.initiative !== null && <span className="puce" title="Initiative">Init. {a.initiative}</span>}
              </header>
              <div className="adversaire-chiffres">
                <span><b>{a.pv}</b>/{a.pvMax} PV</span>
                {a.ca !== null && <span><b>{a.ca}</b> CA</span>}
                {a.rm !== null && <span><b>{a.rm}</b> RM</span>}
              </div>
              <span className="adversaire-jauge"><i className={pct > 50 ? "bon" : pct > 25 ? "moyen" : "bas"} style={{ width: `${pct}%` }} /></span>
              <div className="adversaire-actions">
                <input
                  value={montants[a.id] ?? ""}
                  onChange={(e) => setMontants((m) => ({ ...m, [a.id]: e.target.value }))}
                  placeholder="7 ou 2d6+3"
                  aria-label={`Montant pour ${a.nom}`}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") appliquer(a, -1);
                  }}
                />
                <button className="bouton mini action-degats" onClick={() => appliquer(a, -1)}>Dégâts</button>
                <button className="bouton mini action-soin" onClick={() => appliquer(a, 1)}>Soins</button>
              </div>
              <input className="adversaire-etats" value={a.etats} onChange={(e) => modifier(a.id, { etats: e.target.value })} placeholder="États (secoué, à terre…)" aria-label="États" />
              <textarea value={a.notes} onChange={(e) => modifier(a.id, { notes: e.target.value })} rows={2} placeholder="Notes (attaques, tactique…)" aria-label="Notes" />
              <footer>
                {hors && <span className="puce">hors de combat</span>}
                <span className="espace" />
                <button
                  className="bouton discret danger"
                  onClick={async () => {
                    if (await confirmer(`Retirer ${a.nom} ?`, { titre: "Retirer l'adversaire", ok: "Retirer", danger: true }))
                      enregistrer(liste.filter((x) => x.id !== a.id));
                  }}
                >
                  Retirer
                </button>
              </footer>
            </article>
          );
        })}
      </div>

      {liste.length > 0 && (
        <button
          className="bouton danger fin-rencontre"
          onClick={async () => {
            if (await confirmer("Effacer tous les adversaires (fin de la rencontre) ?", { titre: "Fin de la rencontre", ok: "Tout effacer", danger: true }))
              enregistrer([]);
          }}
        >
          Fin de la rencontre : tout effacer
        </button>
      )}
    </div>
  );
}
