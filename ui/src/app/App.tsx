import { useCallback, useEffect, useState } from "react";
import { api, isTauri, type AppInfo, type WorldInfo } from "../ipc/api";
import { sim, type SimStatus } from "../ipc/sim";
import { PAGES } from "./pages";
import { fr, type Role } from "../i18n/fr";
import { HomePage } from "../features/home/HomePage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { ComingPage } from "../features/coming/ComingPage";
import { SavesPage } from "../features/saves/SavesPage";
import { ImportPage } from "../features/import/ImportPage";
import { Icon } from "../components/icons";
import { GameCtx } from "../features/game/nav";
import * as G from "../features/game/Pages";

export function App() {
  const [page, setPage] = useState("accueil");
  const [param, setParam] = useState<string | undefined>();
  const [role, setRole] = useState<Role>("president");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState<SimStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<string | null>(null);
  const [tick, setTick] = useState(0);
  const load = (k: string) => { try { return JSON.parse(localStorage.getItem(k) ?? "null"); } catch { return null; } };
  const [activeClub, setActiveClubS] = useState<string | null>(load("fws.activeClub"));
  const [activePlayer, setActivePlayerS] = useState<{ uid: string; name: string; club_uid: string | null } | null>(load("fws.activePlayer"));
  const keep = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* stockage indisponible */ } };
  const setActiveClub = (u: string) => { setActiveClubS(u); keep("fws.activeClub", u); };
  const setActivePlayer = (p: typeof activePlayer) => { setActivePlayerS(p); keep("fws.activePlayer", p); };

  const refresh = useCallback(async () => {
    if (!isTauri()) return;
    try {
      const i = await api.appInfo();
      setInfo(i);
      setStatus(i.world ? await sim.status() : null);
      setError(null);
      setTick((t) => t + 1);
    } catch (e) { setError(String(e)); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);

  const go = (p: string, prm?: string) => { setPage(p); setParam(prm); setReport(null); };
  const advance = async (days: number, club: string | null = null) => {
    setBusy(true); setReport(null);
    try { const r = await sim.advance(days, club); setReport(`${r.days} jour(s), ${r.matches} match(s) — ${r.stopped}.`); }
    catch (e) { setReport(String(e)); }
    setBusy(false);
    await refresh();
  };

  const world: WorldInfo | null = info?.world ?? null;
  const current = PAGES.find((p) => p.id === page);
  const started = !!status?.started;
  const blocked = !!status?.pending.length;
  const controlled = status?.controlled ?? [];
  const club = controlled.find(([u]) => u === activeClub)?.[0] ?? controlled[0]?.[0] ?? null;
  const nextClub = role === "president" ? club : role === "player" ? activePlayer?.club_uid ?? null : null;

  const body = () => {
    switch (page) {
      case "accueil": return <><G.Dashboard /><HomePage info={info} role={role} onChange={refresh} /></>;
      case "calendrier": return <G.Calendar />;
      case "championnats": return <G.Leagues />;
      case "competitions": return <G.Competitions />;
      case "europe": return <G.Europe />;
      case "academie": return <G.Academy club={club} />;
      case "clubs": return <G.Clubs param={param} />;
      case "joueurs": return <G.Players param={param} />;
      case "entraineurs": return <G.Coaches />;
      case "transferts": return <G.Transfers />;
      case "finances": return <G.Finances />;
      case "actualites": return <G.NewsPage />;
      case "historique": return <G.History />;
      case "mfa": return <G.Mfa />;
      case "editeurs": return <G.Editors />;
      case "match": return <G.Match param={param} />;
      case "sauvegardes": return <SavesPage world={world} onChange={refresh} />;
      case "import": return <ImportPage world={world} role={role} onChange={refresh} />;
      case "parametres": return <><SettingsPage info={info} /><section className="card"><h2>Export</h2><div className="form"><button className="btn" disabled={!started} onClick={() => void G.downloadExport("clubs")}>Exporter les clubs (JSON)</button><button className="btn" disabled={!started} onClick={() => void G.downloadExport("players")}>Exporter les joueurs (JSON)</button></div></section></>;
      default: return current ? <ComingPage page={current} /> : null;
    }
  };

  return (
    <GameCtx.Provider value={{ status, role, tick, go, refresh, activeClub: club, setActiveClub, activePlayer, setActivePlayer }}>
      <div className="shell">
        <aside className="sidebar" aria-label="Navigation principale">
          <div className="brand"><span className="logo">FWS</span>Miréva</div>
          <nav>
            {PAGES.map((p) => (
              <button key={p.id} className={"nav-item" + (p.id === page ? " active" : "")} onClick={() => go(p.id)} aria-current={p.id === page ? "page" : undefined}>
                <span className="nav-icon"><Icon name={p.id} /></span><span>{p.label}</span>
              </button>
            ))}
          </nav>
          <div className="sidebar-foot">v{info?.version ?? "0.4.0"}</div>
        </aside>
        <div className="main">
          <header className="topbar">
            <div className="topbar-world">
              {world ? <><strong>{world.name}</strong><span className={"tag tag-" + world.provenance}>{fr.provenance[world.provenance]}</span></> : <span className="muted">Aucun monde ouvert</span>}
            </div>
            {(started || world) && <div className="topbar-date">{started ? formatDate(status!.date) : formatDate(world!.current_date)}</div>}
            <label className="topbar-role"><span className="muted">Rôle</span>
              <select value={role} onChange={(e) => setRole(e.target.value as Role)}>{(Object.keys(fr.roles) as Role[]).map((r) => <option key={r} value={r}>{fr.roles[r]}</option>)}</select>
            </label>
            {started && role === "president" && controlled.length > 0 && <select className="pill" value={club ?? ""} onChange={(e) => setActiveClub(e.target.value)} title="Club actif">{controlled.map(([u, n]) => <option key={u} value={u}>{n}</option>)}</select>}
            {started && role === "player" && (activePlayer ? <span className="pill" title="Joueur incarné">{activePlayer.name}</span> : <button className="link" onClick={() => go("joueurs")}>Choisir un joueur à incarner</button>)}
            <div className="time">
              {busy ? <button className="btn" onClick={() => void sim.cancel()}>Interrompre</button> : <>
                {nextClub && <button className="btn" disabled={!started || blocked} onClick={() => void advance(0, nextClub)}>Prochain match</button>}
                <button className="btn" disabled={!started || blocked} onClick={() => void advance(1)}>+1 j</button>
                <button className="btn" disabled={!started || blocked} onClick={() => void advance(7)}>+1 sem.</button>
                <button className="btn" disabled={!started || blocked} onClick={() => void advance(30)}>+1 mois</button>
                <button className="btn primary" disabled={!started || blocked} onClick={() => void advance(0)}>Fin de saison</button>
              </>}
            </div>
          </header>
          {busy && <div className="banner">Simulation en cours…</div>}
          {blocked && <div className="banner">Décision obligatoire : {status!.pending[0].title} — <button className="link" onClick={() => go("mfa")}>centre MFA</button></div>}
          {report && !busy && <div className="banner info">{report}</div>}
          {!isTauri() && <div className="banner">Interface ouverte hors de l'application : les commandes du noyau ne sont pas disponibles.</div>}
          {error && <div className="banner error" role="alert">{error}</div>}
          <main className="content"><div className="grid">{body()}</div></main>
        </div>
      </div>
    </GameCtx.Provider>
  );
}

function formatDate(iso: string): string {
  const [y, m, d] = iso.split("-").map(Number);
  const s = new Date(Date.UTC(y, m - 1, d)).toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  return s.charAt(0).toUpperCase() + s.slice(1);
}
