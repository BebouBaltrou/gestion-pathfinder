// Arbitre de magie : contresort, dissipation de la magie, résistance à la magie. Les comparaisons sont faites
// par le cœur (vues::magie) d'après le Manuel des joueurs ; les lectures sont « à valider » (points M1 à M4).

import { useState } from "react";
import type { Outils } from "../App";
import { api, type DemandeMagie, type ResultatMagie } from "../api";
import { SaisieDe } from "../composants/jeu";
import { lireAdversaires } from "./Adversaires";

function Resultat({ r }: { r: ResultatMagie | null }) {
  if (!r) return null;
  return (
    <div className={"magie-resultat " + (r.reussi ? "reussi" : "rate")} role="status">
      <strong>{r.reussi ? "Réussi" : "Raté"}</strong>
      <span className="magie-chiffres">
        {r.total} contre {r.dd}
      </span>
      <ul>
        {r.explication.map((l) => (
          <li key={l}>{l}</li>
        ))}
      </ul>
      <small>
        {r.source} · <em>lecture à valider</em>
      </small>
    </div>
  );
}

const n = (t: string) => Math.max(0, Math.trunc(Number(t) || 0));

export function ArbitreMagie({ outils }: { outils: Outils }) {
  const adversaires = lireAdversaires(outils.etat.entete?.campagne ?? "").filter((a) => a.rm !== null);
  const [res, setRes] = useState<Record<string, ResultatMagie | null>>({});
  const demander = async (cle: string, d: DemandeMagie) => {
    try {
      setRes((x) => ({ ...x, [cle]: null }));
      const r = await api.arbitreMagie(d);
      setRes((x) => ({ ...x, [cle]: r }));
    } catch {
      setRes((x) => ({ ...x, [cle]: null }));
    }
  };

  // Identifier
  const [artTotal, setArtTotal] = useState("");
  const [niveauSort, setNiveauSort] = useState("3");
  // Contresort par dissipation
  const [cD20, setCD20] = useState<number | null>(null);
  const [cNls, setCNls] = useState("5");
  const [cNlsAdv, setCNlsAdv] = useState("5");
  const [supreme, setSupreme] = useState(false);
  // Dissipation ciblée
  const [dD20, setDD20] = useState<number | null>(null);
  const [dNls, setDNls] = useState("5");
  const [effets, setEffets] = useState<[string, string][]>([["", ""]]);
  // RM
  const [rD20, setRD20] = useState<number | null>(null);
  const [rNls, setRNls] = useState("5");
  const [rm, setRm] = useState("");

  return (
    <div className="page arbitre-magie">
      <div className="titre-page">
        <h1>Arbitre de magie</h1>
        <p>
          Contresort, dissipation de la magie et résistance à la magie, d'après le Manuel des joueurs (p. 12, 207-208, 217,
          287-288). Saisissez le d20 (vrai dé ou 🎲) et les niveaux : l'application compare et cite la règle. Ces lectures sont
          à valider (Bibliothèque › Points à confirmer).
        </p>
      </div>

      <div className="magie-grille">
        <section className="carte pile">
          <h2>Identifier un sort à contrer</h2>
          <p className="doux">Action préparée ; test d'Art de la magie (action libre) contre DD 15 + niveau du sort. Puis lancer le même sort pour le contrer.</p>
          <label className="etiquette-champ">Total du test d'Art de la magie<input value={artTotal} onChange={(e) => setArtTotal(e.target.value)} inputMode="numeric" /></label>
          <label className="etiquette-champ">Niveau du sort adverse<input value={niveauSort} onChange={(e) => setNiveauSort(e.target.value)} inputMode="numeric" /></label>
          <button className="bouton principal" disabled={artTotal.trim() === ""} onClick={() => demander("id", { genre: "identifier", total: Math.trunc(Number(artTotal) || 0), niveau_sort: n(niveauSort) })}>
            Vérifier
          </button>
          <Resultat r={res.id ?? null} />
        </section>

        <section className="carte pile">
          <h2>Contresort par dissipation</h2>
          <p className="doux">Pas besoin d'identifier le sort, mais il faut réussir le test de dissipation (dissipation suprême : +4).</p>
          <SaisieDe etiquette="d20" min={1} max={20} valeur={cD20} onChange={setCD20} pave={false} />
          <label className="etiquette-champ">Votre niveau de lanceur de sorts<input value={cNls} onChange={(e) => setCNls(e.target.value)} inputMode="numeric" /></label>
          <label className="etiquette-champ">Niveau de lanceur de l'adversaire<input value={cNlsAdv} onChange={(e) => setCNlsAdv(e.target.value)} inputMode="numeric" /></label>
          <label className="ligne magie-case"><input type="checkbox" checked={supreme} onChange={(e) => setSupreme(e.target.checked)} /> Dissipation suprême (+4)</label>
          <button className="bouton principal" disabled={cD20 === null} onClick={() => demander("contre", { genre: "contrer", d20: cD20 ?? 1, nls: n(cNls), nls_adverse: n(cNlsAdv), supreme })}>
            Contrer
          </button>
          <Resultat r={res.contre ?? null} />
        </section>

        <section className="carte pile">
          <h2>Dissipation ciblée</h2>
          <p className="doux">Les effets sont essayés du plus haut au plus bas niveau de lanceur ; le premier dont le DD (11 + NLS) est atteint prend fin. Vos propres sorts : réussite automatique.</p>
          <SaisieDe etiquette="d20" min={1} max={20} valeur={dD20} onChange={setDD20} pave={false} />
          <label className="etiquette-champ">Votre niveau de lanceur de sorts<input value={dNls} onChange={(e) => setDNls(e.target.value)} inputMode="numeric" /></label>
          {effets.map(([nom, nls], i) => (
            <div key={i} className="ligne magie-effet">
              <input value={nom} placeholder="Effet (ex. Vol)" onChange={(e) => setEffets((l) => l.map((x, j) => (j === i ? [e.target.value, x[1]] : x)))} aria-label="Effet" />
              <input value={nls} placeholder="NLS" inputMode="numeric" onChange={(e) => setEffets((l) => l.map((x, j) => (j === i ? [x[0], e.target.value] : x)))} aria-label="Niveau de lanceur de l'effet" />
            </div>
          ))}
          <button className="bouton discret" onClick={() => setEffets((l) => [...l, ["", ""]])}>+ un effet</button>
          <button
            className="bouton principal"
            disabled={dD20 === null || !effets.some(([nom, nls]) => nom.trim() && nls.trim())}
            onClick={() =>
              demander("dissiper", {
                genre: "dissiper",
                d20: dD20 ?? 1,
                nls: n(dNls),
                effets: effets.filter(([nom, nls]) => nom.trim() && nls.trim()).map(([nom, nls]) => [nom.trim(), n(nls)]),
              })
            }
          >
            Dissiper
          </button>
          <Resultat r={res.dissiper ?? null} />
        </section>

        <section className="carte pile">
          <h2>Résistance à la magie</h2>
          <p className="doux">Test de niveau de lanceur (d20 + NLS) contre la RM de la cible ; en général seulement pour un sort qui la cible directement.</p>
          {adversaires.length > 0 && (
            <label className="etiquette-champ">
              Adversaire
              <select value="" onChange={(e) => setRm(e.target.value)}>
                <option value="">— choisir pour reprendre sa RM —</option>
                {adversaires.map((a) => (
                  <option key={a.id} value={String(a.rm)}>
                    {a.nom} (RM {a.rm})
                  </option>
                ))}
              </select>
            </label>
          )}
          <SaisieDe etiquette="d20" min={1} max={20} valeur={rD20} onChange={setRD20} pave={false} />
          <label className="etiquette-champ">Votre niveau de lanceur de sorts<input value={rNls} onChange={(e) => setRNls(e.target.value)} inputMode="numeric" /></label>
          <label className="etiquette-champ">RM de la cible<input value={rm} onChange={(e) => setRm(e.target.value)} inputMode="numeric" /></label>
          <button className="bouton principal" disabled={rD20 === null || rm.trim() === ""} onClick={() => demander("rm", { genre: "resistance", d20: rD20 ?? 1, nls: n(rNls), rm: n(rm) })}>
            Tester
          </button>
          <Resultat r={res.rm ?? null} />
        </section>
      </div>
    </div>
  );
}
