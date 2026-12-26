// Fenêtre « fiche » d'un sort ou d'un pouvoir : ce que fait ce qu'on vient de lancer (textes du livre).

import type { ResultatRegle } from "../api";
import { Dialogue } from "./jeu";

export function FicheRegle({ fiche, onFermer }: { fiche: ResultatRegle; onFermer: () => void }) {
  return (
    <Dialogue
      titre={fiche.titre}
      onFermer={onFermer}
      actions={<button className="bouton principal" onClick={onFermer}>Fermer</button>}
    >
      <p className="doux">{fiche.sousTitre}</p>
      {fiche.details.length > 0 && (
        <dl>
          {fiche.details.map(([l, v]) => (
            <div key={l}>
              <dt><strong>{l}</strong></dt>
              <dd>{v}</dd>
            </div>
          ))}
        </dl>
      )}
      {fiche.texte.split("\n").map((p, i) => <p key={i}>{p}</p>)}
      {fiche.source && <p className="doux">{fiche.source}</p>}
    </Dialogue>
  );
}
