// Demande de confirmation dans le style de l'application (remplace la fenêtre grise du système).
// Usage : `if (!(await confirmer("Supprimer ?", { danger: true }))) return;`

import { useEffect, useState } from "react";
import { Dialogue } from "./jeu";

type Options = { titre?: string; ok?: string; danger?: boolean };
type Demande = { message: string; titre: string; ok: string; danger: boolean; resoudre: (v: boolean) => void };

let afficher: ((d: Demande) => void) | null = null;

/** Pose une question oui / non. Sans hôte affiché (cas d'essai), repli sur la fenêtre du système. */
export function confirmer(message: string, options: Options = {}): Promise<boolean> {
  const montrer = afficher;
  if (!montrer) return Promise.resolve(window.confirm(message));
  return new Promise((resoudre) =>
    montrer({
      message,
      titre: options.titre ?? "Confirmer",
      ok: options.ok ?? "Confirmer",
      danger: options.danger ?? false,
      resoudre,
    }),
  );
}

/** À placer une fois dans l'application : affiche les demandes de `confirmer`. */
export function HoteConfirmation() {
  const [demande, setDemande] = useState<Demande | null>(null);
  useEffect(() => {
    afficher = (d) =>
      setDemande((avant) => {
        avant?.resoudre(false); // une nouvelle question remplace l'ancienne (réponse « non »)
        return d;
      });
    return () => {
      afficher = null;
    };
  }, []);
  if (!demande) return null;
  const finir = (v: boolean) => {
    demande.resoudre(v);
    setDemande(null);
  };
  return (
    <Dialogue
      titre={demande.titre}
      onFermer={() => finir(false)}
      actions={
        <>
          <button className="bouton" onClick={() => finir(false)}>
            Annuler
          </button>
          <button className={"bouton principal" + (demande.danger ? " confirmer-danger" : "")} onClick={() => finir(true)}>
            {demande.ok}
          </button>
        </>
      }
    >
      {demande.message.split("\n\n").map((paragraphe, i) => (
        <p key={i} className="confirmation-texte">
          {paragraphe}
        </p>
      ))}
    </Dialogue>
  );
}
