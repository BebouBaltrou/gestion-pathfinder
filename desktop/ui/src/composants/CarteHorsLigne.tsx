// Carte de Golarion hors ligne : trois vues de la carte de PathfinderWiki (monde, Mer Intérieure, Varisie),
// enregistrées dans l'application le 05/12/2026. Zoom à la molette ou aux boutons, déplacement à la souris.

import { useEffect, useRef, useState, type PointerEvent as EvenementPointeur, type WheelEvent as EvenementMolette } from "react";
import monde from "../../cartes/monde.jpg";
import merInterieure from "../../cartes/mer-interieure.jpg";
import varisie from "../../cartes/varisie.jpg";

export type VueHorsLigne = "monde" | "mer-interieure" | "varisie";

export const VUES_HORS_LIGNE: { id: VueHorsLigne; nom: string; image: string }[] = [
  { id: "monde", nom: "Monde", image: monde },
  { id: "mer-interieure", nom: "Mer Intérieure", image: merInterieure },
  { id: "varisie", nom: "Varisie", image: varisie },
];

const ZOOM_MIN = 1;
const ZOOM_MAX = 6;

export function CarteHorsLigne({ vue, onVue }: { vue: VueHorsLigne; onVue: (v: VueHorsLigne) => void }) {
  const [zoom, setZoom] = useState(1);
  const [decalage, setDecalage] = useState({ x: 0, y: 0 });
  const cadre = useRef<HTMLDivElement>(null);
  const glisse = useRef<{ x: number; y: number; dx: number; dy: number } | null>(null);

  // nouvelle vue : on repart de l'image entière
  useEffect(() => {
    setZoom(1);
    setDecalage({ x: 0, y: 0 });
  }, [vue]);

  const zoomer = (facteur: number, cx?: number, cy?: number) => {
    const r = cadre.current?.getBoundingClientRect();
    const nouveau = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, zoom * facteur));
    if (!r || nouveau === zoom) return;
    // garde le point sous la souris (ou le centre) au même endroit
    const px = (cx ?? r.left + r.width / 2) - r.left - r.width / 2;
    const py = (cy ?? r.top + r.height / 2) - r.top - r.height / 2;
    const k = nouveau / zoom;
    setDecalage((d) => (nouveau === 1 ? { x: 0, y: 0 } : { x: px - (px - d.x) * k, y: py - (py - d.y) * k }));
    setZoom(nouveau);
  };

  const molette = (e: EvenementMolette) => zoomer(e.deltaY < 0 ? 1.25 : 0.8, e.clientX, e.clientY);
  const appui = (e: EvenementPointeur) => {
    glisse.current = { x: e.clientX, y: e.clientY, dx: decalage.x, dy: decalage.y };
    (e.target as HTMLElement).setPointerCapture?.(e.pointerId);
  };
  const deplacement = (e: EvenementPointeur) => {
    const g = glisse.current;
    if (!g || zoom === 1) return;
    setDecalage({ x: g.dx + e.clientX - g.x, y: g.dy + e.clientY - g.y });
  };
  const relache = () => {
    glisse.current = null;
  };

  const image = VUES_HORS_LIGNE.find((v) => v.id === vue)?.image ?? monde;
  return (
    <div className="carte-hors-ligne">
      <div className="carte-hors-ligne-barre">
        {VUES_HORS_LIGNE.map((v) => (
          <button key={v.id} className={"bouton" + (v.id === vue ? " actif" : "")} onClick={() => onVue(v.id)}>
            {v.nom}
          </button>
        ))}
        <span className="espace" />
        <button className="bouton icone" aria-label="Zoom avant" onClick={() => zoomer(1.4)}>+</button>
        <button className="bouton icone" aria-label="Zoom arrière" onClick={() => zoomer(1 / 1.4)}>−</button>
        <button className="bouton" onClick={() => { setZoom(1); setDecalage({ x: 0, y: 0 }); }}>Tout voir</button>
      </div>
      <div
        ref={cadre}
        className={"carte-hors-ligne-cadre" + (zoom > 1 ? " deplacable" : "")}
        onWheel={molette}
        onPointerDown={appui}
        onPointerMove={deplacement}
        onPointerUp={relache}
        onPointerCancel={relache}
        onDoubleClick={(e) => zoomer(1.6, e.clientX, e.clientY)}
      >
        <img
          src={image}
          alt={`Carte de Golarion : ${VUES_HORS_LIGNE.find((v) => v.id === vue)?.nom ?? ""}`}
          draggable={false}
          style={{ transform: `translate(${decalage.x}px, ${decalage.y}px) scale(${zoom})` }}
        />
      </div>
      <small className="carte-hors-ligne-source">
        Carte : PathfinderWiki (pf-wikis/mapping), licence CC BY-NC-SA 4.0 — vue enregistrée le 05/12/2026, disponible hors ligne.
      </small>
    </div>
  );
}
