import { useCallback, useEffect, useRef, useState } from "react";
import { api, isTauri, type AppInfo, type WorldInfo } from "../ipc/api";
import { sim, type FixtureOut, type SimStatus } from "../ipc/sim";
import { PAGES, SECTIONS } from "./pages";
import { useMode } from "../theme/mode";
import { hueOf, Scene } from "../theme/art";
import { fr, type Role } from "../i18n/fr";
import { Launcher } from "../features/home/Launcher";
import { HomePage } from "../features/home/HomePage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { ComingPage } from "../features/coming/ComingPage";
import { SavesPage } from "../features/saves/SavesPage";
import { ImportPage } from "../features/import/ImportPage";
import { Icon } from "../components/icons";
import { GameCtx } from "../features/game/nav";
import * as G from "../features/game/Pages";
import * as D from "../features/game/Deals";
import * as V from "../features/game/V10";

export function App() {
  const mode = useMode();
  const [page, setPage] = useState("accueil");
  const [param, setParam] = useState<string | undefined>();
  /** Responsabilité active : n° de mandat, « player » ou « observer ». */
  const [active, setActiveS] = useState<string>(localStorage.getItem("fws.active") ?? "");
  const [playerUid, setPlayerUid] = useState<string | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [status, setStatus] = useState<SimStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<string | null>(null);
  const [entered, setEntered] = useState(false);
  const [dealId, setDealId] = useState<number | null>(null);
  const [unread, setUnread] = useState(0);
  const [tick, setTick] = useState(0);
  const load = (k: string) => { try { return JSON.parse(localStorage.getItem(k) ?? "null"); } catch { return null; } };
  const [activePlayer, setActivePlayerS] = useState<{ uid: string; name: string; club_uid: string | null } | null>(load("fws.activePlayer"));
  const keep = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* stockage indisponible */ } };
  const setActivePlayer = (p: typeof activePlayer) => { setActivePlayerS(p); keep("fws.activePlayer", p); };

  const setActive = (a: string) => { setActiveS(a); try { localStorage.setItem("fws.active", a); } catch { /* stockage indisponible */ } };
  const mandates = status?.mandates ?? [];
  const mandate = active === "player" || active === "observer" ? null : mandates.find((m) => String(m.id) === active) ?? mandates[0] ?? null;
  const role = (mandate?.role ?? (active === "player" ? "player" : "observer")) as Role;
  const entity = mandate && mandate.kind !== "org" ? mandate.entity : null;
  // Couleurs du club ou de la sélection active : utilisées par le mode PLAYER.
  const entityName = mandate && mandate.kind !== "org" ? mandate.name : null;
  useEffect(() => { document.documentElement.style.setProperty("--hue", String(entityName ? hueOf(entityName) : 205)); }, [entityName]);
  const activeRef = useRef(active);
  activeRef.current = active;
  const refresh = useCallback(async () => {
    if (!isTauri()) return;
    try {
      const i = await api.appInfo();
      setInfo(i);
      const stt = i.world ? await sim.status() : null;
      setStatus(stt);
      const a = activeRef.current;
      const m = a === "player" || a === "observer" ? null : stt?.mandates.find((x) => String(x.id) === a) ?? stt?.mandates[0];
      setUnread(m && stt?.started ? await sim.mailUnread(m.role, m.kind === "org" ? null : m.entity) : 0);
      setError(null);
      setTick((t) => t + 1);
    } catch (e) { setError(String(e)); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh, active]);

  const go = (p: string, prm?: string) => { setPage(p); setParam(prm); setReport(null); };
  const advance = async (days: number, club: string | null = null) => {
    setBusy(true); setReport(null);
    try { const r = await sim.advance(days, club); setReport(`${r.days} jour(s), ${r.matches} match(s) — ${r.stopped}.`); }
    catch (e) { setReport(String(e)); }
    setBusy(false);
    await refresh();
  };

  // Prochain match : regarder en 2D (avec avant-match) ou simuler.
  const [choice, setChoice] = useState<{ club: string; fixture: FixtureOut } | null>(null);
  const [pre, setPre] = useState<{ club: string; fixture: FixtureOut } | null>(null);
  const nextFixture = async (club: string) => (await sim.fixtures(0, 100_000_000, club, 500)).filter((f) => f.score === null).sort((a, b) => a.day - b.day)[0];
  const askNext = async (club: string) => {
    const fixture = await nextFixture(club);
    if (fixture) setChoice({ club, fixture });
    else await advance(0, club);
  };
  // Avance jusqu'à la veille du match ; un tirage de coupe peut intercaler un match plus proche.
  const prepare = async (club: string) => {
    setChoice(null); setBusy(true); setReport(null);
    try {
      for (let i = 0; i < 20; i++) {
        const fixture = await nextFixture(club);
        const today = (await sim.status()).date;
        if (!fixture) break;
        const gap = Math.round((Date.parse(fixture.date) - Date.parse(today)) / 86_400_000) - 1;
        if (gap <= 0) { setPre({ club, fixture }); setPage("avantmatch"); break; }
        const r = await sim.advance(gap);
        if (r.stopped !== "Date atteinte") { setReport(`${r.days} jour(s), ${r.matches} match(s) — ${r.stopped}.`); break; }
      }
    } catch (e) { setReport(String(e)); }
    setBusy(false);
    await refresh();
  };
  const playMatch = async (watch: boolean) => {
    if (!pre) return;
    setBusy(true); setReport(null);
    try { await sim.advance(1); setParam(`${pre.fixture.season}:${pre.fixture.id}${watch ? ":live" : ""}`); setPage("match"); }
    catch (e) { setReport(String(e)); }
    setPre(null); setBusy(false);
    await refresh();
  };

  const world: WorldInfo | null = info?.world ?? null;
  const current = PAGES.find((p) => p.id === page);
  const started = !!status?.started;
  const blocked = !!status?.pending.length;
  const clubRole = role === "president" || role === "sporting_director" || role === "coach";
  const club = clubRole ? entity : null;
  const nextClub = entity ?? (role === "player" ? activePlayer?.club_uid ?? null : null);
  // Activer un club : la première fonction tenue dans ce club.
  const setActiveClub = (u: string) => { const m = mandates.find((x) => x.entity === u); if (m) setActive(String(m.id)); };
  const hidden = new Set(role === "national_coach" ? ["transferts", "finances", "academie"] : role === "mfa" || role === "efl_manager" || role === "observer" || role === "player" ? ["formation", "academie"] : role === "coach" ? ["finances"] : []);

  const body = () => {
    switch (page) {
      case "accueil": return <><G.Dashboard /><HomePage info={info} role={role} onChange={refresh} /></>;
      case "calendrier": return <G.Calendar />;
      case "championnats": return <G.Leagues />;
      case "competitions": return <G.Competitions />;
      case "fonctions": return <V.Mandates />;
      case "enquetes": return <V.Cases key={param} param={param} />;
      case "selections": return <V.Selections nation={role === "national_coach" ? entity : null} />;
      case "formation": return <G.Formation club={role === "president" || role === "coach" || role === "national_coach" ? entity : null} />;
      case "europe": return <G.Europe />;
      case "academie": return <G.Academy club={club} />;
      case "clubs": return <G.Clubs param={param} />;
      case "joueurs": return <G.Players param={param} />;
      case "entraineurs": return <G.Coaches />;
      case "transferts": return <D.TransferMarket club={club} />;
      case "messages": return <D.Mailbox club={entity} />;
      case "finances": return <G.Finances club={role === "president" ? club : null} />;
      case "actualites": return <G.NewsPage />;
      case "historique": return <G.History />;
      case "mfa": return <><G.Mfa /><D.AwardsPanel /></>;
      case "editeurs": return <G.Editors />;
      case "match": return <G.Match key={param} param={param} />;
      case "avantmatch": return pre ? <G.PreMatch fixture={pre.fixture} club={pre.club} edit={(role === "president" || role === "coach") && pre.club === entity} onPlay={(w) => void playMatch(w)} /> : <G.Calendar />;
      case "sauvegardes": return <SavesPage world={world} onChange={refresh} />;
      case "import": return <ImportPage world={world} role={role} onChange={refresh} />;
      case "parametres": return <><SettingsPage info={info} /><section className="card"><h2>Export</h2><div className="form"><button className="btn" disabled={!started} onClick={() => void G.downloadExport("clubs")}>Exporter les clubs (JSON)</button><button className="btn" disabled={!started} onClick={() => void G.downloadExport("players")}>Exporter les joueurs (JSON)</button></div></section></>;
      default: return current ? <ComingPage page={current} /> : null;
    }
  };

  if (!entered) {
    return <>{mode === "player" && <Scene />}<Launcher info={info} role={role} refresh={refresh} onEnter={(o) => {
      if (o?.role) setActive(o.role === "player" || o.role === "observer" ? o.role : "");
      setPage(o?.page ?? "accueil"); setParam(undefined); setEntered(true);
    }} /></>;
  }

  return (
    <GameCtx.Provider value={{ status, role, tick, go, openDeal: setDealId, unread, refresh, activeClub: club, setActiveClub, activePlayer, setActivePlayer, mandate, setMandate: (id) => setActive(String(id)), openPlayer: setPlayerUid }}>
      {mode === "player" && <Scene />}
      <div className="shell">
        <aside className="sidebar" aria-label="Navigation principale">
          <div className="brand"><span className="logo">FWS</span>Miréva</div>
          <nav>
            {SECTIONS.map(([s, title]) => {
              const items = PAGES.filter((p) => p.section === s && !hidden.has(p.id));
              const alert = s === "club" && unread > 0;
              return (
                <div key={s} className={"nav-sec" + (current?.section === s || (page === "match" && s === "comp") ? " on" : "")}>
                  <button className="nav-title" tabIndex={mode === "player" ? 0 : -1} onClick={() => mode === "player" && go(items[0].id)}>{title}{alert && <span className="dot" aria-label="messages non lus" />}</button>
                  <div className="nav-items">{items.map((p) => (
                    <button key={p.id} className={"nav-item" + (p.id === page ? " active" : "")} onClick={() => go(p.id)} aria-current={p.id === page ? "page" : undefined}>
                      <span className="nav-icon"><Icon name={p.id} /></span><span className="nav-label">{p.label}</span>{p.id === "messages" && unread > 0 && <span className="nav-count">{unread}</span>}
                    </button>
                  ))}</div>
                </div>
              );
            })}
          </nav>
          <button className="btn menu-btn" onClick={() => setEntered(false)}>☰ Menu principal</button>
          <div className="sidebar-foot">v{info?.version ?? "0.4.0"}</div>
        </aside>
        <div className="main">
          <header className="topbar">
            <div className="topbar-world">
              {world ? <><strong>{world.name}</strong><span className={"tag tag-" + world.provenance}>{fr.provenance[world.provenance]}</span></> : <span className="muted">Aucun monde ouvert</span>}
            </div>
            {(started || world) && <div className="topbar-date">{started ? formatDate(status!.date) : formatDate(world!.current_date)}</div>}
            <label className="topbar-role"><span className="muted">Entité active</span>
              <select value={mandate ? String(mandate.id) : active} onChange={(e) => setActive(e.target.value)} title="Changer de club, de sélection ou d'organisation">
                {([["Clubs", "club"], ["Sélections", "nation"], ["Organisations", "org"]] as const).map(([l, k]) => mandates.some((m) => m.kind === k) && <optgroup key={k} label={l}>{mandates.filter((m) => m.kind === k).map((m) => <option key={m.id} value={String(m.id)}>{m.name} · {m.role_name}{m.unread ? ` (${m.unread})` : ""}</option>)}</optgroup>)}
                <optgroup label="Autres vues"><option value="player">{fr.roles.player}</option><option value="observer">{fr.roles.observer}</option></optgroup>
              </select></label>
            {started && mandates.length > 1 && <button className="pill" title="Voir toutes mes fonctions" onClick={() => go("fonctions")}>{mandates.length} fonctions</button>}
            {started && role === "player" && (activePlayer ? <span className="pill" title="Joueur incarné">{activePlayer.name}</span> : <button className="link" onClick={() => go("joueurs")}>Choisir un joueur à incarner</button>)}
            <div className="time">
              {busy ? <button className="btn" onClick={() => void sim.cancel()}>Interrompre</button> : <>
                {nextClub && <button className="btn" disabled={!started || blocked} onClick={() => void askNext(nextClub)}>Prochain match</button>}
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
          <main className="content"><div className="grid page-in" key={page}>{body()}</div></main>
        </div>
      </div>
      {choice && <div className="modal-back" onClick={() => setChoice(null)}><div className="card choice" onClick={(e) => e.stopPropagation()}>
        <h2>{choice.fixture.home} – {choice.fixture.away}</h2>
        <p className="muted">{choice.fixture.competition} · {choice.fixture.date}</p>
        <div className="form">
          <button className="btn primary" onClick={() => void prepare(choice.club)}>Regarder en 2D</button>
          <button className="btn" onClick={() => { const c = choice.club; setChoice(null); void advance(0, c); }}>Simuler le match</button>
          <button className="btn" onClick={() => setChoice(null)}>Annuler</button>
        </div>
      </div></div>}
      {playerUid && <V.PlayerWindow uid={playerUid} onClose={() => setPlayerUid(null)} manage={(d, reload) => <G.PlayerManage d={d} reload={reload} />} />}
      {dealId !== null && <D.DealModal id={dealId} onClose={() => { setDealId(null); void refresh(); }} />}
    </GameCtx.Provider>
  );
}

function formatDate(iso: string): string {
  const [y, m, d] = iso.split("-").map(Number);
  const s = new Date(Date.UTC(y, m - 1, d)).toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  return s.charAt(0).toUpperCase() + s.slice(1);
}
