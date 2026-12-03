import { useEffect, useState } from "react";
import type { Outils } from "../App";
import { api, PageHistorique, type LigneJournal } from "../api";

/** Le journal regroupé par jour de campagne (du plus récent au plus ancien) : la frise. */
function jours(journal: LigneJournal[]): [number, string, LigneJournal[]][] {
  const groupes: [number, string, LigneJournal[]][] = [];
  for (const e of journal) {
    const dernier = groupes[groupes.length - 1];
    if (dernier && dernier[0] === e.jour) dernier[2].push(e);
    else groupes.push([e.jour, e.date, [e]]);
  }
  return groupes;
}
import { Markdown } from "../composants/Markdown";

export function Historique({ outils }: { outils: Outils }) {
  const [p, setP] = useState<PageHistorique | null>(null);

  useEffect(() => {
    api.pageHistorique().then(setP);
  }, [outils.version]);

  if (!p) return null;

  return (
    <div className="page">
      <div className="titre-page">
        <h1>Historique</h1>
        <p>Toutes les opérations, dans l'ordre. Annuler (Ctrl+Z) retire la dernière ; Rétablir (Ctrl+Y) la remet.</p>
      </div>

      <ResumeSeance outils={outils} />

      {p.annulees.length > 0 && (
        <section className="section">
          <h2>Annulées (peuvent être rétablies)</h2>
          <div className="carte pile">
            {p.annulees.map((e) => (
              <span className="doux" style={{ textDecoration: "line-through" }} key={e.numero}>
                #{e.numero} · jour {e.jour} · {e.texte}
              </span>
            ))}
          </div>
        </section>
      )}

      <section className="section">
        <h2>Journal ({p.journal.length} opérations)</h2>
        {p.journal.length === 0 ? (
          <p className="doux">Rien pour l'instant.</p>
        ) : (
          <div className="frise">
            {jours(p.journal).map(([jour, date, lignes]) => (
              <div className="frise-jour" key={jour}>
                <div className="frise-date">
                  <strong>Jour {jour}</strong>
                  <small>{date}</small>
                </div>
                <ol className="frise-evenements">
                  {lignes.map((e) => (
                    <li key={e.numero}>
                      <span className="frise-numero">#{e.numero}</span>
                      <span>{e.texte}</span>
                    </li>
                  ))}
                </ol>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

/** Résumé de séance : les opérations d'une période, prêtes à copier ou à garder en note de session. */
function ResumeSeance({ outils }: { outils: Outils }) {
  const jour = outils.etat.entete?.jour ?? 0;
  const [du, setDu] = useState(Math.max(0, jour - 7));
  const [au, setAu] = useState(jour);
  const [texte, setTexte] = useState<string | null>(null);
  const [copie, setCopie] = useState(false);
  const preparer = async () => {
    setCopie(false);
    setTexte(await api.resumePeriode(du, au));
  };
  return (
    <section className="section resume-seance">
      <h2>Résumé de séance</h2>
      <p className="doux">
        Les opérations faites entre deux jours de campagne, regroupées par jour : à copier pour le groupe ou à garder dans
        les notes.
      </p>
      <div className="ligne" style={{ gap: 10, flexWrap: "wrap", alignItems: "center" }}>
        <label>
          Du jour <input type="number" min={0} value={du} onChange={(e) => setDu(Math.max(0, Number(e.target.value) || 0))} style={{ width: 90 }} />
        </label>
        <label>
          au jour <input type="number" min={0} value={au} onChange={(e) => setAu(Math.max(0, Number(e.target.value) || 0))} style={{ width: 90 }} />
        </label>
        <button className="bouton" onClick={() => { setDu(Math.max(0, jour - 7)); setAu(jour); }}>7 derniers jours</button>
        <button className="bouton principal" onClick={preparer}>Préparer le résumé</button>
      </div>
      {texte && (
        <div className="carte pile" style={{ marginTop: 12 }}>
          <Markdown texte={texte} />
          <div className="ligne" style={{ gap: 10, justifyContent: "flex-end" }}>
            <button
              className="bouton"
              onClick={async () => {
                try {
                  await navigator.clipboard.writeText(texte);
                  setCopie(true);
                } catch {
                  setCopie(false);
                }
              }}
            >
              {copie ? "Copié ✓" : "Copier"}
            </button>
            <button
              className="bouton principal"
              onClick={() => outils.agir(api.creerNote("session", null, `Résumé — jours ${Math.min(du, au)} à ${Math.max(du, au)}`, texte, ["résumé"]))}
            >
              Enregistrer en note de session
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
