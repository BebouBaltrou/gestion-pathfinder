// Aide des raccourcis clavier (touche « ? » ou F1, ou Ctrl+K « raccourcis »).

import { Dialogue } from "./jeu";

const RACCOURCIS: [string, string][] = [
  ["Ctrl + K", "Rechercher partout : pages, héros, notes, sorts, dons, états ; lancer des dés (« 2d6+3 »)"],
  ["Alt + 1 … 6", "Espaces : Ce soir, Table, Héros, Domaines, Chronique, Bibliothèque"],
  ["Alt + T", "Mode table : l'aventure en grand, sans barres"],
  ["Alt + N", "Panneau de notes de la partie"],
  ["Ctrl + Z / Ctrl + Y", "Annuler / rétablir la dernière action"],
  ["F11", "Plein écran"],
  ["? ou F1", "Cette aide"],
  ["Échap", "Fermer une fenêtre"],
];

export function AideRaccourcis({ onFermer }: { onFermer: () => void }) {
  return (
    <Dialogue titre="Raccourcis clavier" onFermer={onFermer} actions={<button className="bouton principal" onClick={onFermer}>Fermer</button>}>
      <dl className="aide-raccourcis">
        {RACCOURCIS.map(([touches, effet]) => (
          <div key={touches}>
            <dt>
              {touches.split(" ").map((t, i) => (t === "+" || t === "/" || t === "…" || t === "ou" ? <span key={i}> {t} </span> : <kbd key={i}>{t}</kbd>))}
            </dt>
            <dd>{effet}</dd>
          </div>
        ))}
      </dl>
    </Dialogue>
  );
}
