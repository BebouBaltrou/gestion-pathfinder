// Synchronisation Wi-Fi entre le PC et le téléphone, et QR code de téléchargement de l'application Android.
// Le PC affiche un QR code ; le téléphone le scanne. Aucun service extérieur.

import { useEffect, useRef, useState } from "react";
import type { Outils } from "../App";
import { appeler, type Retour } from "../api";
import { adresseApk, BUILD_ANDROID } from "./MiseAJour";

type Ligne = {
  nom: string;
  action: "rien" | "versPc" | "versTelephone" | "question";
  modifieTel: number | null;
  modifiePc: number | null;
};

const date = (s: number | null) => (s === null ? "absente" : new Date(s * 1000).toLocaleString("fr-FR"));
const titre = (nom: string) => (nom === "modeles_personnels.json" ? "Modèles personnels" : nom.replace(/\.json$/, ""));

/** QR code dessiné par le cœur (SVG affiché comme image, sur fond blanc). */
function CodeQr({ texte }: { texte: string }) {
  const [svg, setSvg] = useState("");
  useEffect(() => {
    appeler<string>("qr_svg", { texte }).then(setSvg, () => setSvg(""));
  }, [texte]);
  return svg ? (
    <img
      src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`}
      alt="QR code"
      width={260}
      height={260}
      style={{ display: "block", background: "#fff", margin: "10px 0" }}
    />
  ) : null;
}

function CotePc({ outils }: { outils: Outils }) {
  const [code, setCode] = useState("");
  const [message, setMessage] = useState("");
  const [erreur, setErreur] = useState("");
  const [apk, setApk] = useState("");

  // dernier message déjà traité : gardé d'un affichage à l'autre, sinon la notification revient en boucle
  const precedent = useRef("");
  useEffect(() => () => void appeler("synchro_arreter"), []);
  useEffect(() => {
    if (!code) return;
    const t = window.setInterval(async () => {
      const m = (await appeler<string | null>("synchro_etat")) ?? "";
      if (m === precedent.current) return;
      precedent.current = m;
      setMessage(m);
      if (m.startsWith("Synchronisation terminée")) {
        void outils.agir(Promise.resolve<Retour>({ ok: true, alerte: false, message: m }));
      }
    }, 700);
    return () => window.clearInterval(t);
  }, [code, outils]);

  return (
    <>
      <p className="doux">
        Le PC et le téléphone doivent être sur le même Wi-Fi. Au premier essai, Windows demande l'autorisation : coche
        « Réseaux privés ». Rien ne passe par Internet.
      </p>
      {code ? (
        <>
          <p>Sur le téléphone : Paramètres, « Téléphone et synchronisation », « Scanner le QR code du PC ».</p>
          <CodeQr texte={code} />
          <p className="doux">{message}</p>
          <button
            className="bouton discret"
            onClick={() => {
              void appeler("synchro_arreter");
              setCode("");
            }}
          >
            Fermer
          </button>
        </>
      ) : (
        <button
          className="bouton principal"
          onClick={() => {
            setErreur("");
            precedent.current = "";
            appeler<string>("synchro_demarrer").then(setCode, (e) => setErreur(String(e)));
          }}
        >
          Synchroniser avec le téléphone
        </button>
      )}
      {erreur && <p className="doux">{erreur}</p>}
      <h3>Installer l'application Android</h3>
      {apk ? (
        <>
          <p className="doux">Scanne ce code avec l'appareil photo du téléphone pour télécharger l'application.</p>
          <CodeQr texte={apk} />
          <p className="doux" style={{ wordBreak: "break-all" }}>
            {apk}
          </p>
        </>
      ) : (
        <button className="bouton discret" onClick={() => void adresseApk().then(setApk)}>
          Afficher le QR code de téléchargement
        </button>
      )}
    </>
  );
}

function CoteTelephone({ outils }: { outils: Outils }) {
  const [code, setCode] = useState("");
  const [lignes, setLignes] = useState<Ligne[] | null>(null);
  const [choix, setChoix] = useState<Record<string, string>>({});
  const [etat, setEtat] = useState("");

  const scanner = async () => {
    setEtat("");
    setLignes(null);
    try {
      const appareil = await import("@tauri-apps/plugin-barcode-scanner");
      if ((await appareil.requestPermissions()) !== "granted") {
        setEtat("L'accès à l'appareil photo est nécessaire pour lire le QR code.");
        return;
      }
      // l'appareil photo s'affiche derrière la page : on la rend transparente le temps du scan
      document.documentElement.classList.add("scan-en-cours");
      const lu = await appareil
        .scan({ windowed: true, formats: [appareil.Format.QRCode] })
        .finally(() => document.documentElement.classList.remove("scan-en-cours"));
      setEtat("Comparaison avec le PC…");
      const l = await appeler<Ligne[]>("synchro_preparer", { code: lu.content });
      setCode(lu.content);
      setLignes(l);
      setChoix({});
      setEtat("");
    } catch (e) {
      setEtat(String(e));
    }
  };

  const appliquer = async () => {
    setEtat("Synchronisation…");
    await outils.agir(appeler<Retour>("synchro_appliquer", { code, choix }));
    setLignes(null);
    setEtat("");
  };

  const questions = lignes?.filter((l) => l.action === "question") ?? [];
  const versPc = lignes?.filter((l) => l.action === "versPc").length ?? 0;
  const versTel = lignes?.filter((l) => l.action === "versTelephone").length ?? 0;

  return (
    <>
      <p className="doux">
        Sur le PC : Paramètres, « Téléphone et synchronisation », « Synchroniser avec le téléphone ». Même Wi-Fi des deux
        côtés. Aucune campagne n'est supprimée.
      </p>
      <button className="bouton principal" onClick={() => void scanner()}>
        Scanner le QR code du PC
      </button>
      {lignes && (
        <>
          <p>
            {versPc} à envoyer au PC, {versTel} à recevoir, {questions.length} à choisir.
          </p>
          {questions.map((l) => (
            <div className="carte" key={l.nom}>
              <strong>{titre(l.nom)}</strong>
              <p className="doux">
                {l.modifiePc === null || l.modifieTel === null
                  ? "Supprimée d'un côté depuis la dernière synchronisation. La recopier ?"
                  : "Modifiée des deux côtés. Laquelle garder ?"}
              </p>
              {(
                [
                  ["pc", "Version du PC", l.modifiePc],
                  ["telephone", "Version du téléphone", l.modifieTel],
                  ["", "Ne rien faire pour l'instant", null],
                ] as const
              )
                .filter(([v, , d]) => v === "" || d !== null)
                .map(([v, libelle, d]) => (
                  <label className="doux" key={v} style={{ display: "block", minHeight: 36 }}>
                    <input
                      type="radio"
                      name={l.nom}
                      checked={(choix[l.nom] ?? "") === v}
                      onChange={() => setChoix({ ...choix, [l.nom]: v })}
                    />{" "}
                    {libelle}
                    {d !== null && ` (modifiée le ${date(d)})`}
                  </label>
                ))}
            </div>
          ))}
          <button className="bouton principal" onClick={() => void appliquer()}>
            Synchroniser
          </button>
        </>
      )}
      {etat && <p className="doux">{etat}</p>}
      <button
        className="bouton principal annuler-scan"
        onClick={() => void import("@tauri-apps/plugin-barcode-scanner").then((m) => m.cancel())}
      >
        Annuler le scan
      </button>
    </>
  );
}

export function Synchro({ outils }: { outils: Outils }) {
  return (
    <section className="section">
      <h2>Synchronisation Wi-Fi</h2>
      {BUILD_ANDROID > 0 ? <CoteTelephone outils={outils} /> : <CotePc outils={outils} />}
    </section>
  );
}
