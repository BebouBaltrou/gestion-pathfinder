import { useEffect, useMemo, useState } from "react";
import type { Outils } from "../App";
import { api, PagePoints, type StatutPointDoc, type SuiviPoints } from "../api";
import { Markdown } from "../composants/Markdown";
import { ouvrirLien } from "../lien-interne";

export function Points({ outils }: { outils: Outils }) {
  const [p, setP] = useState<PagePoints | null>(null);

  useEffect(() => {
    api.pagePoints().then(setP);
  }, [outils.version]);

  if (!p) return null;

  return (
    <div className="page">
      <div className="titre-page">
        <h1>Points à confirmer</h1>
        <p>Règles ambiguës ou incohérentes du livre, et la lecture appliquée par l'application</p>
      </div>

      {p.avertissementsMasques && (
        <p className="doux">Les avertissements sont masqués dans les calculs (Paramètres), mais restent listés ici.</p>
      )}

      {p.controles.length > 0 && (
        <section className="section">
          <h2>Contrôles du référentiel</h2>
          {p.controles.map((c) => (
            <div className="alerte" key={c}>
              <span className="point" />
              <span className="texte">{c}</span>
            </div>
          ))}
        </section>
      )}

      <section className="section">
        <h2>{p.total} points, dont {p.ouverts} ouvert(s)</h2>
        {p.points.map((x) => (
          <article className="carte pile" key={x.code}>
            <div className="ligne" style={{ gap: 12 }}>
              <strong style={{ color: "var(--or)" }}>{x.code}</strong>
              <span
                className="badge"
                style={{
                  marginLeft: 0,
                  color: x.ouvert ? "var(--orange)" : "var(--vert)",
                  border: `1px solid ${x.ouvert ? "var(--orange)" : "var(--vert)"}`,
                }}
              >
                {x.ouvert ? "ouvert" : "validé"}
              </span>
              <span className="doux">{x.source}</span>
            </div>
            <span>{x.question}</span>
            <span style={{ color: "var(--or-clair)" }}>Lecture appliquée : {x.lectureAppliquee}</span>
            {x.decision && <span className="doux">{x.decision}</span>}
          </article>
        ))}
      </section>

      <SuiviDocuments outils={outils} />
    </div>
  );
}

const STATUTS: { id: StatutPointDoc; nom: string; couleur: string }[] = [
  { id: "aConfirmer", nom: "À confirmer", couleur: "var(--rouge)" },
  { id: "aValider", nom: "Lecture à valider", couleur: "var(--orange)" },
  { id: "tranche", nom: "Tranché", couleur: "var(--vert)" },
  { id: "sur", nom: "Sûr", couleur: "var(--texte-doux)" },
  { id: "note", nom: "Note", couleur: "var(--texte-doux)" },
];

/** Les règles en suspens des documents de travail, réunies et filtrables (à trancher avec le MJ). */
function SuiviDocuments({ outils }: { outils: Outils }) {
  const [suivi, setSuivi] = useState<SuiviPoints | null>(null);
  const [domaine, setDomaine] = useState("");
  const [statuts, setStatuts] = useState<StatutPointDoc[]>(["aConfirmer", "aValider"]);
  const [texte, setTexte] = useState("");
  useEffect(() => {
    api.suiviPoints().then(setSuivi, () => setSuivi(null));
  }, []);
  const domaines = useMemo(() => [...new Set((suivi?.points ?? []).map((p) => p.domaine))], [suivi]);
  const visibles = useMemo(() => {
    const t = texte.trim().toLowerCase();
    return (suivi?.points ?? []).filter(
      (p) =>
        (!domaine || p.domaine === domaine) &&
        statuts.includes(p.statut) &&
        (!t || p.texte.toLowerCase().includes(t) || p.section.toLowerCase().includes(t)),
    );
  }, [suivi, domaine, statuts, texte]);
  if (!suivi) return null;
  const basculer = (s: StatutPointDoc) => setStatuts((l) => (l.includes(s) ? l.filter((x) => x !== s) : [...l, s]));
  return (
    <section className="section suivi-points">
      <h2>Règles en suspens des documents de travail</h2>
      <p className="doux">
        {suivi.aConfirmer} question(s) à confirmer, {suivi.aValider} lecture(s) à valider et {suivi.tranches} point(s) déjà
        tranché(s), relevés dans les six fichiers « POINTS_A_CONFIRMER » (aventure, biens, combat, fiches, objets, sorts). À
        trancher avec le MJ ; la décision s'inscrit ensuite dans le fichier concerné.
      </p>
      <div className="suivi-filtres">
        <select value={domaine} onChange={(e) => setDomaine(e.target.value)} aria-label="Domaine">
          <option value="">Tous les domaines</option>
          {domaines.map((d) => (
            <option key={d} value={d}>
              {d}
            </option>
          ))}
        </select>
        {STATUTS.map((s) => (
          <button
            key={s.id}
            type="button"
            className={"suivi-statut" + (statuts.includes(s.id) ? " actif" : "")}
            style={{ ["--couleur" as string]: s.couleur }}
            aria-pressed={statuts.includes(s.id)}
            onClick={() => basculer(s.id)}
          >
            {s.nom} ({suivi.points.filter((p) => p.statut === s.id && (!domaine || p.domaine === domaine)).length})
          </button>
        ))}
        <input value={texte} onChange={(e) => setTexte(e.target.value)} placeholder="Filtrer…" aria-label="Filtrer les points" />
      </div>
      {visibles.length === 0 && <p className="doux">Aucun point avec ces filtres.</p>}
      {visibles.map((p, i) => {
        const statut = STATUTS.find((s) => s.id === p.statut);
        return (
          <article className="carte pile suivi-point" key={`${p.fichier}-${p.section}-${p.numero}-${i}`}>
            <div className="ligne" style={{ gap: 10, flexWrap: "wrap" }}>
              <strong className="suivi-domaine">{p.domaine}</strong>
              <span className="doux">
                {p.section}
                {p.numero && ` · n° ${p.numero}`}
              </span>
              <span className="suivi-badge" style={{ ["--couleur" as string]: statut?.couleur }}>
                {statut?.nom}
              </span>
            </div>
            <Markdown texte={p.texte} onLien={(g, c) => ouvrirLien(g, c, outils.aller)} />
          </article>
        );
      })}
    </section>
  );
}
