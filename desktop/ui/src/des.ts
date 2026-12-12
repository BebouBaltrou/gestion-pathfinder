// Lanceur de dés de la palette (Ctrl+K) : « 1d20+5 », « 2d6 + 3 », « 3d8-1+2d4 », « d20 ».
// Simple tirage au hasard, sans règle de jeu : la saisie de dés physiques reste possible partout.

export type Jet = { expression: string; total: number; detail: string; heure: string };

const TERME = String.raw`(?:\d*d\d+|\d+)`;
const EXPRESSION = new RegExp(String.raw`^[+-]?${TERME}(?:[+-]${TERME})*$`);

function normaliser(texte: string): string {
  return texte.toLowerCase().replace(/dé/g, "d").replace(/\s+/g, "");
}

/** Vrai si le texte est une expression de dés (au moins un « dX »). */
export function estExpressionDes(texte: string): boolean {
  const s = normaliser(texte);
  return EXPRESSION.test(s) && /d\d/.test(s);
}

function tirer(faces: number): number {
  const a = new Uint32Array(1);
  crypto.getRandomValues(a);
  return (a[0] % faces) + 1;
}

/** Lance l'expression ; null si elle n'est pas valable (au plus 100 dés de 1000 faces par terme). */
export function lancer(texte: string): Jet | null {
  const s = normaliser(texte);
  if (!estExpressionDes(s)) return null;
  let total = 0;
  const morceaux: string[] = [];
  for (const brut of s.match(/[+-]?[^+-]+/g) ?? []) {
    const negatif = brut.startsWith("-");
    const terme = brut.replace(/^[+-]/, "");
    const lien = negatif ? "− " : morceaux.length ? "+ " : "";
    const m = /^(\d*)d(\d+)$/.exec(terme);
    if (m) {
      const n = Number(m[1] || 1);
      const faces = Number(m[2]);
      if (n < 1 || n > 100 || faces < 1 || faces > 1000) return null;
      const des = Array.from({ length: n }, () => tirer(faces));
      const somme = des.reduce((a, b) => a + b, 0);
      total += negatif ? -somme : somme;
      morceaux.push(`${lien}${n}d${faces} [${des.join(", ")}]`);
    } else {
      const v = Number(terme);
      total += negatif ? -v : v;
      morceaux.push(`${lien || "+ "}${v}`);
    }
  }
  const maintenant = new Date();
  const heure = `${String(maintenant.getHours()).padStart(2, "0")}:${String(maintenant.getMinutes()).padStart(2, "0")}`;
  return { expression: s, total, detail: morceaux.join(" "), heure };
}
