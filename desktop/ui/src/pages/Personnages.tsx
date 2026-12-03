import { useEffect, useState } from "react";
import type { Outils } from "../App";
import { api, formaterPo } from "../api";
import type { FicheVue, LignePersonnage } from "../fiche-types";
import { Creation } from "./fiche/Creation";
import { FicheComplete } from "./fiche/FicheComplete";
import { ImportPdf } from "./fiche/ImportPdf";
import { LimiteErreur } from "../composants/LimiteErreur";
import { SuiviPersonnage } from "./SuiviPersonnage";
import { prendreDemande } from "../lien-interne";
import { imagePortrait } from "../composants/Portrait";
import { Dialogue } from "../composants/jeu";

/** Liste des personnages joueurs et, pour celui choisi, sa fiche. */
export function Personnages({ outils }: { outils: Outils }) {
  const [liste, setListe] = useState<LignePersonnage[]>([]);
  const [choisi, setChoisi] = useState<number | null>(null);
  const [fiche, setFiche] = useState<FicheVue | null>(null);
  const [creation, setCreation] = useState(false);
  const [importPdf, setImportPdf] = useState(false);
  const [nouveau, setNouveau] = useState(false);
  const [niveauVise, setNiveauVise] = useState(1);
  const [nom, setNom] = useState("");
  const [po, setPo] = useState("0");

  useEffect(() => {
    // Un lien interne (« [[pj:2]] », palette Ctrl+K) peut demander un personnage précis.
    const demande = Number(prendreDemande("pj") ?? NaN);
    api.listePersonnages().then((l) => {
      setListe(l);
      setChoisi((c) =>
        l.some((p) => p.id === demande) ? demande : c !== null && l.some((p) => p.id === c) ? c : (l[0]?.id ?? null),
      );
    });
  }, [outils.version]);

  useEffect(() => setNiveauVise(1), [choisi]);

  useEffect(() => {
    if (choisi === null) {
      setFiche(null);
      return;
    }
    api.fichePersonnage(choisi).then(setFiche, () => setFiche(null));
  }, [choisi, outils.version]);

  const pj = liste.find((p) => p.id === choisi) ?? null;

  const ajouter = async () => {
    const r = await outils.agir(api.creerPersonnage(nom, Math.max(0, Number(po) || 0)));
    if (r?.ok) {
      setNom("");
      setPo("0");
    }
  };

  const image = pj ? imagePortrait(pj.id) : null;

  return (
    <div className="page heros">
      <div className="heros-bandeau" role="tablist" aria-label="Personnages">
        {liste.map((p) => {
          const img = imagePortrait(p.id);
          return (
            <button
              key={p.id}
              type="button"
              role="tab"
              aria-selected={p.id === choisi}
              className={"heros-onglet" + (p.id === choisi ? " actif" : "")}
              onClick={() => {
                setChoisi(p.id);
                setCreation(false);
              }}
            >
              <span className="heros-medaillon" aria-hidden="true">
                {img ? <img src={img} alt="" /> : p.nom.slice(0, 1).toUpperCase()}
              </span>
              <span className="heros-onglet-texte">
                <strong>{p.nom}</strong>
                <small>{p.fiche ? `${p.fiche.classes}` : "fiche à créer"}</small>
              </span>
              {p.fiche && p.fiche.niveauxEnAttente > 0 && <span className="heros-point" title="Niveau à monter" />}
            </button>
          );
        })}
        <button type="button" className="heros-onglet nouveau" onClick={() => setNouveau(true)}>
          <span className="heros-medaillon" aria-hidden="true">+</span>
          <span className="heros-onglet-texte">
            <strong>Nouveau héros</strong>
            <small>créer ou importer</small>
          </span>
        </button>
      </div>

      {nouveau && (
        <Dialogue titre="Nouveau héros" onFermer={() => setNouveau(false)}>
          <form
            className="formulaire"
            onSubmit={async (e) => {
              e.preventDefault();
              await ajouter();
              setNouveau(false);
            }}
          >
            <div>
              <label className="etiquette-champ" htmlFor="nom-pj">Nom</label>
              <input id="nom-pj" className="champ large" value={nom} onChange={(e) => setNom(e.target.value)} />
            </div>
            <div>
              <label className="etiquette-champ" htmlFor="po-pj">Or de départ (po)</label>
              <input id="po-pj" className="champ large" inputMode="numeric" value={po} onChange={(e) => setPo(e.target.value)} />
            </div>
            <button className="bouton principal" type="submit" disabled={!nom.trim()}>
              Ajouter
            </button>
          </form>
          <p className="doux">
            ou{" "}
            <button
              className="bouton discret"
              onClick={() => {
                setNouveau(false);
                setImportPdf(true);
              }}
            >
              importer une fiche PDF (en développement)
            </button>
          </p>
        </Dialogue>
      )}

      {importPdf && <ImportPdf outils={outils} onFini={() => setImportPdf(false)} />}

      {!pj && (
        <div className="heros-vide">
          <h1>Aucun héros pour l'instant</h1>
          <p>Créez le premier personnage : sa fiche se calculera ensuite à partir des règles du Manuel des joueurs.</p>
          <button className="bouton principal grand" onClick={() => setNouveau(true)}>
            Créer un héros
          </button>
        </div>
      )}

      {pj && (
        <header className="heros-tete">
          <span className="heros-portrait" aria-hidden="true">
            {image ? <img src={image} alt="" /> : pj.nom.slice(0, 1).toUpperCase()}
          </span>
          <div className="heros-identite">
            <h1>{pj.nom}</h1>
            <p>{pj.fiche ? `${pj.fiche.race} · ${pj.fiche.classes}` : "Pas encore de fiche"}</p>
            <div className="heros-puces">
              <span className="puce">{pj.lieu ? `à ${pj.lieu}` : "sans localité"}</span>
              <span className="puce or">{formaterPo(pj.compte.pc)}</span>
              {pj.prestige !== null && <span className="puce">Prestige {pj.prestige}</span>}
              {pj.acolyteDe && <span className="puce">acolyte de {pj.acolyteDe}</span>}
              {pj.fiche && pj.fiche.niveauxEnAttente > 0 && <span className="puce or">niveau à monter</span>}
            </div>
          </div>
          {pj.fiche && (
            <div className="heros-chiffres">
              <span><b>{pj.fiche.niveau}</b>niveau</span>
              <span><b>{pj.fiche.pv}</b>PV</span>
              <span><b>{pj.fiche.ca}</b>CA</span>
              <span><b>{pj.fiche.xp}</b>XP</span>
            </div>
          )}
          <div className="heros-liens">
            <button className="bouton" onClick={() => outils.aller("inventaire")}>Inventaire</button>
            <button className="bouton" onClick={() => outils.aller("aventure")}>Aventure</button>
          </div>
        </header>
      )}

      {pj && !fiche && !creation && (
        <div className="carte vide">
          <p>Ce personnage n'a pas encore de fiche.</p>
          <button className="bouton principal" onClick={() => setCreation(true)}>Créer la fiche</button>
        </div>
      )}
      {pj && !fiche && creation && (
        <Creation
          outils={outils}
          pj={pj}
          onFini={(n) => {
            setNiveauVise(n);
            setCreation(false);
          }}
        />
      )}
      {pj && fiche && (
        <LimiteErreur cle={pj.id}>
          <FicheComplete outils={outils} pj={pj} fiche={fiche} niveauVise={niveauVise} />
        </LimiteErreur>
      )}
      {pj && <SuiviPersonnage outils={outils} pj={pj} />}
    </div>
  );
}
