import { useSyncExternalStore } from "react";
import { Scene } from "./art";

/** Identité graphique : PRO (sobre) ou PLAYER (jeu vidéo). Préférence de l'application, indépendante des parties. */
export type Mode = "pro" | "player";
const KEY = "fws.mode";
const read = (): Mode | null => { try { const v = localStorage.getItem(KEY); return v === "pro" || v === "player" ? v : null; } catch { return null; } };
let chosen: Mode | null = read();
const subs = new Set<() => void>();
const apply = () => { document.documentElement.dataset.mode = chosen ?? "pro"; };
apply();

export function setMode(m: Mode) {
  chosen = m;
  try { localStorage.setItem(KEY, m); } catch { /* stockage indisponible : valable pour cette session */ }
  apply();
  subs.forEach((f) => f());
}
const sub = (f: () => void) => { subs.add(f); return () => { subs.delete(f); }; };
/** Mode choisi, ou null au premier lancement. */
export const useChosenMode = () => useSyncExternalStore(sub, () => chosen);
export const useMode = (): Mode => useChosenMode() ?? "pro";

const INFO: [Mode, string, string][] = [
  ["pro", "PRO", "Sobre et dense : le bureau d'un dirigeant, tableaux et chiffres d'abord."],
  ["player", "PLAYER", "Immersif : stade de nuit, couleurs du club, cartes de joueurs et tableaux d'affichage."],
];
export function ModePicker() {
  const cur = useChosenMode();
  return (
    <div className="mode-pick" role="radiogroup" aria-label="Mode graphique">
      {INFO.map(([m, t, d]) => (
        <button key={m} role="radio" aria-checked={cur === m} className={"mode-card mode-" + m + (cur === m ? " on" : "")} onClick={() => setMode(m)}>
          <span className="mode-prev" aria-hidden>
            {m === "player" ? <Scene /> : <span className="mode-lines"><i /><i /><i /><i /></span>}
          </span>
          <b>{t}</b><small>{d}</small>{cur === m && <em>Actif</em>}
        </button>
      ))}
    </div>
  );
}
