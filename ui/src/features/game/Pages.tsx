import { useEffect, useRef, useState, type CSSProperties } from "react";
import { sim, ATTR_LABELS, type ClubRow, type FixtureOut, type MatchDetail, type PlayerOut, type SimStatus } from "../../ipc/sim";
import { Card, Gen, Msg, Pager, Table, useDebounced, useLoad } from "../../components/ui";
import { useMode } from "../../theme/mode";
import { hueOf, Stadium } from "../../theme/art";
import { useGame } from "./nav";
import { AwardsList } from "./Deals";
import { Cup, ClubEleven, Debts, EuroExtra, Pitch, PlayerCard, PlayerLink, eur, BallonPanel, CoachPanel } from "./V10";

export const NotStarted = () => {
  const { go } = useGame();
  return <Card wide title="Simulation non démarrée"><p className="muted">Ouvrez un monde puis lancez la simulation depuis l'Accueil.</p><button className="btn" onClick={() => go("accueil")}>Aller à l'Accueil</button></Card>;
};

function dayOf(iso: string): number {
  const [y, m, d] = iso.split("-").map(Number);
  return Math.round((Date.UTC(y, m - 1, d) - Date.UTC(2027, 6, 1)) / 86400000);
}

export function MatchList({ rows }: { rows: FixtureOut[] }) {
  const { go } = useGame();
  return <Table rows={rows} empty="Aucun match." onRow={(f) => f.score && go("match", `${f.season}:${f.id}`)} cols={[
    { head: "Date", cell: (f) => <span title={f.date}>{f.date.slice(8)}/{f.date.slice(5, 7)}/{f.date.slice(2, 4)}</span> },
    { head: "Compétition", cell: (f) => <span className="cut" title={f.competition}>{f.competition}</span> },
    { head: "Domicile", cell: (f) => <span className="clubcell rev"><Crest name={f.home} />{f.home}</span>, className: "right home" },
    { head: "Score", cell: (f) => f.score ? <strong className="score">{f.score}</strong> : <span className="score void">—</span>, className: "center" },
    { head: "Extérieur", cell: (f) => <span className="clubcell"><Crest name={f.away} />{f.away}</span> },
  ]} />;
}

// ---------- Tableau de bord ----------
export function Dashboard() {
  const { status, tick, go, refresh, activeClub } = useGame();
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const mine = activeClub;
  const today = status ? dayOf(status.date) : 0;
  const next = useLoad(() => (status?.started ? sim.fixtures(today, today + 90, mine, 8) : Promise.resolve([])), [status?.date, mine, tick]);
  const last = useLoad(() => (status?.started ? sim.fixtures(today - 30, today, mine, 50) : Promise.resolve([])), [status?.date, mine, tick]);
  const news = useLoad(() => (status?.started ? sim.news(0, 8, null) : Promise.resolve([])), [status?.date, tick]);
  const clubs = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [status?.date, tick]);
  if (!status) return null;
  if (!status.started) {
    return (
      <Card wide title="Lancer la simulation">
        <p>Le monde ouvert n'est pas encore simulé. Le lancement place les clubs et joueurs importés, puis complète la pyramide de 512 clubs avec des clubs et joueurs <strong>générés, marqués comme tels</strong>.</p>
        <button className="btn primary" disabled={busy} onClick={async () => { setBusy(true); try { await sim.start(localStorage.getItem("fws-kings") !== "0"); await refresh(); setMsg({ ok: true, text: "Simulation lancée." }); } catch (e) { setMsg({ ok: false, text: String(e) }); } setBusy(false); }}>{busy ? "Création du monde…" : "Lancer la simulation"}</button>
        <Msg m={msg} />
      </Card>
    );
  }
  const played = (last.data ?? []).filter((f) => f.score).slice(-5);
  return (
    <>
      <ClubHero status={status} active={mine} clubs={clubs.data ?? []} next={(next.data ?? []).find((f) => !f.score)} go={go} />
      {status.pending.length > 0 && <Card wide title="Décision obligatoire"><p className="confirm">{status.pending[0].title}</p><p className="muted">Rôle habilité : Directeur de la MFA.</p><button className="btn primary" onClick={() => go("mfa")}>Ouvrir le centre MFA</button></Card>}
      {status.notes.length > 0 && <Card wide title="À savoir">{status.notes.map((n) => <p key={n} className="muted">{n}</p>)}</Card>}
      <Card wide title="Vos clubs"><div className="tiles">{status.controlled.map(([uid, name]) => { const c = (clubs.data ?? []).find((x) => x.uid === uid); return (
        <button key={uid} className="tile" onClick={() => go("clubs", uid)}><Crest name={name} /><div><b>{name}</b><small>{c ? `${c.division} ${c.group}` : ""}</small></div>{c && <><Gen v={c.avg_gen} /><span className={"tile-bal " + (c.balance_cents < 0 ? "error" : "ok")}>{c.balance}</span></>}</button>); })}</div></Card>
      <Card title={`Prochains matchs — ${status.controlled.find(([u]) => u === mine)?.[1] ?? ""}`}><MatchList rows={(next.data ?? []).filter((f) => !f.score)} /></Card>
      <Card title="Derniers résultats"><MatchList rows={played} /></Card>
      <Card title="Actualités" actions={<button className="btn" onClick={() => go("actualites")}>Tout voir</button>}>
        {(news.data ?? []).map((n, i) => <div key={i} className="news"><span className="snap-meta">{n.date} · {n.category}</span><div><strong>{n.title}</strong></div><div className="muted">{n.body}</div></div>)}
      </Card>
    </>
  );
}

// ---------- Championnats ----------
export function Leagues() {
  const { status, tick, go } = useGame();
  const [div, setDiv] = useState("kings-league");
  const [grp, setGrp] = useState("A");
  const groups = status?.divisions.find((d) => d[0] === div)?.[2] ?? ["A"];
  const rows = useLoad(() => (status?.started ? sim.standings(div, grp) : Promise.resolve([])), [div, grp, tick, status?.date]);
  const proj = useLoad(() => (status?.started ? sim.projection() : Promise.resolve([])), [tick, status?.date]);
  const zone = new Map(proj.data ?? []);
  if (!status?.started) return <NotStarted />;
  return (
    <Card wide title="Classements" actions={
      <div className="form">
        <select value={div} onChange={(e) => { setDiv(e.target.value); setGrp("A"); }}>{status.divisions.map((d) => <option key={d[0]} value={d[0]}>{d[1]}</option>)}</select>
        <select value={grp} onChange={(e) => setGrp(e.target.value)}>{groups.map((g) => <option key={g}>{g}</option>)}</select>
      </div>}>
      <Table rows={rows.data ?? []} onRow={(r) => go("clubs", r.club.uid)} rowClass={(r) => `standing ${r.pos <= 3 ? "podium" : ""} z-${zone.get(r.club.uid) ?? "none"} ${r.club.controlled ? "mine" : ""}`} cols={[
        { head: "#", cell: (r) => <span className="rank">{r.pos}{r.played > 0 && <ZoneIcon k={zone.get(r.club.uid)} />}</span> },
        { head: "Club", cell: (r) => <span className="clubcell"><Crest name={r.club.name} />{r.club.name}{r.club.controlled && <span className="tag tag-official">vous</span>}{r.club.generated && <span className="tag">généré</span>}</span> },
        { head: "J", cell: (r) => r.played }, { head: "G", cell: (r) => r.won }, { head: "N", cell: (r) => r.drawn }, { head: "P", cell: (r) => r.lost },
        { head: "BP", cell: (r) => r.gf }, { head: "BC", cell: (r) => r.ga }, { head: "Diff", cell: (r) => r.gf - r.ga }, { head: "Pts", cell: (r) => <span className="pts"><i style={{ width: `${Math.max(0, Math.min(100, (r.points / Math.max(1, rows.data?.[0]?.points ?? 1)) * 100))}%` }} /><strong>{r.points}</strong></span> },
      ]} />
      <p className="snap-meta legend"><ZoneIcon k="up" /> montée <ZoneIcon k="barrage" /> barrage <ZoneIcon k="down" /> descente — projection d'après le classement actuel (validée par la MFA en fin de saison).</p>
      <p className="snap-meta">Départage provisoire (D-02 non tranchée) : points, différence de buts, buts marqués, fair-play.</p>
    </Card>
  );
}

// ---------- Calendrier ----------
export function Calendar() {
  const { status, tick } = useGame();
  const [span, setSpan] = useState(7);
  const [offset, setOffset] = useState(0);
  const [club, setClub] = useState<string>("");
  const today = status ? dayOf(status.date) : 0;
  const rows = useLoad(() => (status?.started ? sim.fixtures(today + offset, today + offset + span - 1, club || null, 400) : Promise.resolve([])), [today, offset, span, club, tick]);
  if (!status?.started) return <NotStarted />;
  return (
    <Card wide title="Calendrier" actions={
      <div className="form">
        <select value={span} onChange={(e) => setSpan(Number(e.target.value))}><option value={1}>Journée</option><option value={7}>Semaine</option><option value={31}>Mois</option><option value={366}>Saison</option></select>
        <select value={club} onChange={(e) => setClub(e.target.value)}><option value="">Tous les clubs</option>{status.controlled.map(([u, n]) => <option key={u} value={u}>{n}</option>)}</select>
        <button className="btn" onClick={() => setOffset(offset - span)}>‹</button><button className="btn" onClick={() => setOffset(0)}>Aujourd'hui</button><button className="btn" onClick={() => setOffset(offset + span)}>›</button>
      </div>}>
      <MatchList rows={rows.data ?? []} />
    </Card>
  );
}

// ---------- Compétitions ----------
export function Competitions() {
  const { status, tick } = useGame();
  const rows = useLoad(() => (status?.started ? sim.fixtures(0, 99999, null, 5000, true) : Promise.resolve([])), [tick, status?.date]);
  if (!status?.started) return <NotStarted />;
  return (
    <>
      <Cup />
      <Card wide title="Barrages de montée"><MatchList rows={rows.data ?? []} /></Card>
    </>
  );
}

// ---------- Match et 2D ----------
/** Positions des 22 joueurs et du ballon à la minute `t` (terrain 105 × 68, le club à domicile attaque vers la droite). */
function pitchView(r: MatchDetail["result"], t: number) {
  const sides = (r.lineups ?? []).map((s) => s.map(([p, x, y]) => ({ p, x, y })));
  for (const e of r.events) {
    if (e.minute > t || e.player == null) continue;
    const s = sides[e.home_side ? 0 : 1];
    if (!s) continue;
    if (e.kind === "sub") { const o = s.find((q) => q.p === e.other); if (o) o.p = e.player; }
    if (e.kind === "red") { const i = s.findIndex((q) => q.p === e.player); if (i >= 0) s.splice(i, 1); }
  }
  const step = Math.floor(t * 4);
  const rnd = (n: number) => { const v = Math.sin(n * 127.1 + 311.7) * 43758.5453; return v - Math.floor(v); };
  const now = r.events.filter((e) => e.minute === Math.floor(t) && e.kind !== "sub" && e.kind !== "injury").pop();
  const side = now ? (now.home_side ? 0 : 1) : rnd(Math.floor(t)) * 100 < r.stats.possession_home ? 0 : 1;
  const team = sides[side] ?? [];
  const holder = team.length > 1 ? 1 + Math.floor(rnd(step) * (team.length - 1)) : 0;
  let bx = 52.5, by = 34;
  if (now && t % 1 >= 0.25) { bx = (now.home_side ? now.x : 100 - now.x) * 1.05; by = now.y * 0.68; if (now.kind === "goal") { bx = now.home_side ? 104 : 1; by = 34; } }
  else if (t > 0 && team[holder]) { const q = team[holder]; const d = (q.y / 100) * 80 + 10 + rnd(step + 7) * 12; bx = (side === 0 ? d : 100 - d) * 1.05; by = (side === 0 ? q.x : 100 - q.x) * 0.68; }
  const players = sides.flatMap((s, i) => s.map((q, k) => {
    const keeper = k === 0 && q.y < 15;
    const push = keeper ? 0.06 : 0.42;
    const base = 4 + q.y * 0.55;
    const x = (i === 0 ? base : 105 - base) + (bx - 52.5) * push + (keeper ? 0 : (rnd(step * 31 + k + i * 11) - 0.5) * 4);
    const y = (i === 0 ? q.x : 100 - q.x) * 0.68 + (by - 34) * (keeper ? 0.1 : 0.22) + (keeper ? 0 : (rnd(step * 17 + k + i * 13) - 0.5) * 3);
    return { p: q.p, home: i === 0, x: Math.max(2, Math.min(103, x)), y: Math.max(2, Math.min(64, y)) };
  }));
  return { players, bx, by, goal: now?.kind === "goal" && t % 1 >= 0.25 };
}
export function Match({ param }: { param?: string }) {
  const parts = (param ?? "0:0").split(":");
  const [season, id] = parts.map(Number);
  const live = parts[2] === "live";
  const m = useLoad(() => sim.match(season, id), [season, id]);
  const [t, setT] = useState(0);
  const [speed, setSpeed] = useState(live ? 1 : 0); // minutes de jeu par seconde
  const end = m.data ? (m.data.result.pens ? 121 : m.data.result.extra_time ? 120 : 90) : 121;
  useEffect(() => { if (!speed) return; const h = setInterval(() => setT((x) => Math.min(end, x + 0.25)), 250 / speed); return () => clearInterval(h); }, [speed, end]);
  useEffect(() => { if (t >= end) setSpeed(0); }, [t, end]);
  if (m.error) return <Card wide title="Match"><p className="error">{m.error}</p></Card>;
  const d: MatchDetail | null = m.data;
  if (!d) return null;
  const r = d.result;
  const name = (p: number | null) => (p == null ? "" : d.names[String(p)] ?? "?");
  const uidOf = (p: number | null) => (p == null ? null : d.uids[String(p)]);
  const shown = r.events.filter((e) => e.minute <= t);
  const score = [shown.filter((e) => e.kind === "goal" && e.home_side).length, shown.filter((e) => e.kind === "goal" && !e.home_side).length];
  const cur = shown[shown.length - 1];
  const label: Record<string, string> = { goal: "⚽ But", save: "Arrêt", miss: "Tir manqué", yellow: "🟨 Carton jaune", red: "🟥 Carton rouge", injury: "Blessure", sub: "Remplacement", offside: "Hors-jeu", pen_scored: "Tir au but réussi", pen_missed: "Tir au but manqué" };
  const hidden = live && t < end; // en direct : ni score final ni statistiques avant la fin
  const view = pitchView(r, t);
  return (
    <>
      <Card wide title={`${d.fixture.home || "Domicile"} ${score[0]} – ${score[1]} ${d.fixture.away || "Extérieur"}`}>
        <p className="muted">{d.fixture.competition} · {d.fixture.date} · {r.attendance.toLocaleString("fr-FR")} spectateurs · {r.weather} · {hidden ? "en direct" : <>score final {r.hg}-{r.ag}{r.extra_time ? " ap" : ""}{r.pens ? ` (${r.pens[0]}-${r.pens[1]} tab)` : ""}</>}</p>
        <svg viewBox="0 0 105 68" className="pitch" role="img" aria-label="Terrain">
          <defs><pattern id="turf" width="21" height="68" patternUnits="userSpaceOnUse"><rect width="10.5" height="68" fill="#12603a" /><rect x="10.5" width="10.5" height="68" fill="#0f5533" /></pattern></defs><rect x="0" y="0" width="105" height="68" className="grass" />
          <line x1="52.5" y1="0" x2="52.5" y2="68" className="mark" /><circle cx="52.5" cy="34" r="9.15" className="mark" fill="none" />
          <rect x="0" y="13.8" width="16.5" height="40.3" className="mark" fill="none" /><rect x="88.5" y="13.8" width="16.5" height="40.3" className="mark" fill="none" />
          {view.players.map((p) => <g key={p.p} className={"dot " + (p.home ? "home" : "away")} style={{ transform: `translate(${p.x}px, ${p.y}px)` }}><title>{name(p.p)}</title><circle r="1.9" /><text y="4.6">{name(p.p).split(" ").slice(-1)[0]}</text></g>)}
          <circle cx="0" cy="0" r="1.1" className={"ball" + (view.goal ? " goal" : "")} style={{ transform: `translate(${view.bx}px, ${view.by}px)` }} />
        </svg>
        <div className="form">
          <span className="mono">{Math.floor(Math.min(t, r.extra_time ? 120 : 90))}′</span>
          <input type="range" min={0} max={end} value={Math.floor(t)} onChange={(e) => setT(Number(e.target.value))} style={{ flex: 1 }} />
          <button className="btn" onClick={() => { if (t >= end) setT(0); setSpeed(speed ? 0 : 1); }}>{speed ? "Pause" : "Lecture"}</button>
          <button className="btn" onClick={() => setSpeed(speed >= 4 ? 12 : 4)}>Accélérer</button>
          <button className="btn" onClick={() => { setSpeed(0); setT(end); }}>Fin du match</button>
        </div>
        {cur && <p><strong>{cur.minute}′ {label[cur.kind] ?? cur.kind}</strong> — <PlayerLink uid={uidOf(cur.player)}>{name(cur.player)}</PlayerLink>{cur.other != null && cur.kind === "goal" ? ` (passe de ${name(cur.other)})` : ""}{cur.kind === "sub" ? ` remplace ${name(cur.other)}` : ""}</p>}
      </Card>
      {!hidden && <Card title="Statistiques">
        <Table rows={[
          ["Possession", `${r.stats.possession_home} %`, `${100 - r.stats.possession_home} %`], ["Tirs", r.stats.shots[0], r.stats.shots[1]], ["Tirs cadrés", r.stats.on_target[0], r.stats.on_target[1]],
          ["Arrêts", r.stats.saves[0], r.stats.saves[1]], ["Corners", r.stats.corners[0], r.stats.corners[1]], ["Fautes", r.stats.fouls[0], r.stats.fouls[1]], ["Hors-jeu", r.stats.offsides[0], r.stats.offsides[1]],
        ] as [string, any, any][]} cols={[{ head: "", cell: (x) => x[0] }, { head: "Domicile", cell: (x) => x[1] }, { head: "Extérieur", cell: (x) => x[2] }]} />
      </Card>}
      <Card title="Commentaires">
        <div className="feed">{shown.filter((e) => e.kind !== "miss").slice().reverse().map((e, i) => <div key={i}><span className="mono">{e.minute}′</span> {e.home_side ? "🏠" : "✈"} {label[e.kind] ?? e.kind} — <PlayerLink uid={uidOf(e.player)}>{name(e.player)}</PlayerLink>{e.kind === "goal" && e.other != null ? ` (${name(e.other)})` : ""}</div>)}</div>
      </Card>
    </>
  );
}

// ---------- Joueurs ----------
export function Players({ param }: { param?: string }) {
  const { status, tick, openPlayer } = useGame();
  const [q, setQ] = useState(param ?? "");
  const [pos, setPos] = useState("");
  const [sort, setSort] = useState("gen");
  const [free, setFree] = useState(false);
  const [offset, setOffset] = useState(0);
  const dq = useDebounced(q);
  const page = useLoad(() => (status?.started ? sim.players(dq, pos || null, sort, offset, 50, free) : Promise.resolve({ total: 0, items: [] })), [dq, pos, sort, offset, free, tick, status?.date]);
  if (!status?.started) return <NotStarted />;
  return (
    <>
      <Card wide title="Joueurs" actions={
        <div className="form">
          <input placeholder="Nom ou club…" value={q} onChange={(e) => { setQ(e.target.value); setOffset(0); }} />
          <select value={pos} onChange={(e) => { setPos(e.target.value); setOffset(0); }}><option value="">Tous postes</option>{["G", "DD", "DC", "DG", "MDC", "MC", "MOC", "AD", "AG", "BU"].map((p) => <option key={p}>{p}</option>)}</select>
          <select value={sort} onChange={(e) => setSort(e.target.value)}><option value="gen">GEN</option><option value="potential">Potentiel</option><option value="goals">Buts</option><option value="age">Âge</option></select>
          <label className="check"><input type="checkbox" checked={free} onChange={(e) => setFree(e.target.checked)} /> Libres</label>
        </div>}>
        <Table rows={page.data?.items ?? []} onRow={(p) => openPlayer(p.uid)} card={(p) => <PlayerCard p={p} />} cols={[
          { head: "Nom", cell: (p) => <>{p.name}{p.generated && <span className="tag">généré</span>}{p.injured && <span className="tag tag-err">blessé</span>}</> },
          { head: "Âge", cell: (p) => p.age }, { head: "Poste", cell: (p) => p.pos }, { head: "Profil", cell: (p) => p.profile }, { head: "GEN", cell: (p) => <Gen v={p.gen} /> }, { head: "Pot.", cell: (p) => p.potential },
          { head: "Club", cell: (p) => p.club ?? <span className="muted">libre</span> }, { head: "Valeur", cell: (p) => p.value }, { head: "MJ", cell: (p) => p.apps }, { head: "Buts", cell: (p) => p.goals },
        ]} />
        <Pager offset={offset} limit={50} total={page.data?.total ?? 0} onChange={setOffset} />
      </Card>
    </>
  );
}

/** Actions permises sur un joueur selon vos fonctions (onglet « Gestion » de sa fiche). */
export function PlayerManage({ d, reload }: { d: any; reload: () => void }) {
  const p: PlayerOut = d.player;
  const { role, mandate, status, setActivePlayer, openDeal, refresh } = useGame();
  const buyers: [string, string][] = d.buyers;
  const [buyer, setBuyer] = useState(buyers.find(([u]) => u === mandate?.entity)?.[0] ?? buyers[0]?.[0] ?? "");
  const [attrs, setAttrs] = useState<number[]>(p.attrs);
  const [pot, setPot] = useState(p.potential);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [years, setYears] = useState("3");
  const [wage, setWage] = useState("");
  useEffect(() => { setAttrs(p.attrs); setPot(p.potential); setMsg(null); }, [p.uid]);
  const act = async (f: () => Promise<any>, ok?: string) => { try { const r = await f(); setMsg({ ok: true, text: typeof r === "string" ? r : ok ?? "Fait." }); reload(); await refresh(); } catch (e) { setMsg({ ok: false, text: String(e) }); } };
  // Fonction exercée dans le club acheteur : c'est elle qui ouvre la négociation, même si une autre entité est active.
  const buyRole = status?.mandates.find((m) => m.entity === buyer && (m.role === "president" || m.role === "sporting_director"))?.role ?? role;
  const none = !d.manage && !buyers.length && role !== "efl_manager" && role !== "player" && !d.academy;
  const pick = <select value={buyer} onChange={(e) => setBuyer(e.target.value)}>{buyers.map(([u, n]) => <option key={u} value={u}>{n}</option>)}</select>;
  return (
    <>
      {!d.manage && buyers.length > 0 && !p.retired && <><h3>Recruter</h3><div className="form">{pick}<button className="btn primary" onClick={() => void act(async () => { const id = await sim.dealOpen(buyRole, buyer, p.uid); openDeal(id); return "Négociation ouverte."; })}>Négocier ce joueur</button></div></>}
      {d.manage && <><h3>Contrat</h3><div className="form">
        <label>Années<input value={years} onChange={(e) => setYears(e.target.value.replace(/\D/g, ""))} /></label><label>Salaire hebdo (€)<input value={wage} onChange={(e) => setWage(e.target.value.replace(/\D/g, ""))} /></label>
        <button className="btn" disabled={!wage || !years} onClick={() => void act(() => sim.renew(p.uid, Number(years), Number(wage)))}>Prolonger</button>
        <button className="btn" onClick={() => { if (confirm(`Libérer ${p.name} ? Indemnité : 26 semaines de salaire.`)) void act(() => sim.release(p.uid)); }}>Libérer</button></div>
        {buyers.length > 0 && <><h3>Prêt</h3><div className="form">{pick}<button className="btn" onClick={() => void act(() => sim.loan(p.uid, buyer), "Prêt enregistré jusqu'à la fin de saison.")}>Prêter à ce club</button></div></>}</>}
      {d.academy && <div className="form"><button className="btn" onClick={() => void act(() => sim.academyPromote(p.uid))}>Promouvoir en équipe première</button></div>}
      {role === "efl_manager" && <><h3>Éditeur EFL</h3><div className="form">
        {ATTR_LABELS.map((l, i) => <label key={l}>{l}<input value={attrs[i]} onChange={(e) => { const v = [...attrs]; v[i] = Number(e.target.value.replace(/\D/g, "")) || 0; setAttrs(v); }} /></label>)}
        <label>Potentiel<input value={pot} onChange={(e) => setPot(Number(e.target.value.replace(/\D/g, "")) || 0)} /></label>
        <button className="btn primary" onClick={() => void act(async () => { await sim.eflEdit(role, p.uid, attrs, pot); return "Joueur modifié et journalisé."; })}>Enregistrer (EFL)</button></div></>}
      {role === "player" && <div className="form"><button className="btn primary" onClick={() => { setActivePlayer({ uid: p.uid, name: p.name, club_uid: p.club_uid }); setMsg({ ok: true, text: `Vous incarnez ${p.name}.` }); }}>Incarner ce joueur</button></div>}
      {none && <p className="muted">Aucune action possible avec vos fonctions actuelles. Les négociations demandent une fonction de Président ou de Directeur sportif, l'édition celle d'EFL Manager.</p>}
      <Msg m={msg} />
    </>
  );
}

// ---------- Clubs ----------
export function Clubs({ param }: { param?: string }) {
  const { status, tick, go, refresh, setActiveClub, openPlayer } = useGame();
  const [q, setQ] = useState("");
  const [uid, setUid] = useState<string | null>(param ?? null);
  useEffect(() => setUid(param ?? null), [param]);
  const mode = useMode();
  const dq = useDebounced(q);
  const list = useLoad(() => (status?.started && !uid ? sim.clubs(dq) : Promise.resolve([])), [dq, uid, tick]);
  const det = useLoad(() => (status?.started && uid ? sim.club(uid) : Promise.resolve(null)), [uid, tick, status?.date]);
  const [amount, setAmount] = useState("");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const hon = useLoad(() => (status?.started && uid ? sim.clubHonours(uid) : Promise.resolve(null)), [uid, tick]);
  if (!status?.started) return <NotStarted />;
  const pres = status.mandates.some((m) => m.entity === uid && m.role === "president");
  const mineAny = status.mandates.some((m) => m.entity === uid);
  if (uid && det.data) {
    const d = det.data;
    return (
      <>
        <Card wide title={d.club.name} actions={<button className="btn" onClick={() => { setUid(null); go("clubs"); }}>‹ Tous les clubs</button>}>
          {mode === "player" && <div className="club-id" style={{ "--hue": hueOf(d.club.name) } as CSSProperties}><Crest name={d.club.name} big /><div><b>{d.club.name}</b><span>{d.club.division} · {d.club.city}</span></div><Stadium name={d.stadium} club={d.club.name} capacity={d.capacity} /></div>}
          <dl className="facts">
            <dt>Division</dt><dd>{d.club.division} · groupe {d.club.group}</dd><dt>Ville · stade</dt><dd>{d.club.city} · {d.stadium} ({d.capacity.toLocaleString("fr-FR")} places)</dd>
            <dt>Couleurs</dt><dd>{d.colors}</dd><dt>Dispositif</dt><dd>{d.formation}{hon.data?.style ? ` · ${hon.data.style}` : ""}</dd>{hon.data?.philosophy && <><dt>Philosophie</dt><dd>{hon.data.philosophy}</dd></>}<dt>Entraîneur</dt><dd>{d.coach} (qualité {d.coach_quality}, provisoire)</dd><dt>Réputation</dt><dd>{d.club.reputation}</dd>
            <dt>Solde</dt><dd className={d.club.balance_cents < 0 ? "error" : ""}>{d.club.balance}</dd>{d.points_penalty > 0 && <><dt>Sanction</dt><dd className="error">−{d.points_penalty} pts</dd></>}
            <dt>Provenance</dt><dd>{d.club.generated ? "club généré (provisoire)" : "club officiel"}{d.club.controlled ? " · vous y exercez une fonction" : ""}</dd>
          </dl>
          <div className="form">{mineAny ? <button className="btn" onClick={() => setActiveClub(d.club.uid)}>Activer ce club</button> : d.club.division && <button className="btn" onClick={async () => { try { await sim.setControl(d.club.uid, true); await refresh(); det.reload(); setMsg({ ok: true, text: "Vous présidez ce club." }); } catch (e) { setMsg({ ok: false, text: String(e) }); } }}>Prendre la présidence</button>}<button className="btn" onClick={() => go("fonctions")}>Gérer mes fonctions</button></div>
          {pres && (
            <div className="form"><label>Injection du propriétaire (€)<input value={amount} onChange={(e) => setAmount(e.target.value.replace(/\D/g, ""))} /></label>
              <button className="btn" disabled={!amount} onClick={async () => { try { await sim.inject(d.club.uid, Number(amount)); setMsg({ ok: true, text: "Injection enregistrée au journal." }); det.reload(); } catch (e) { setMsg({ ok: false, text: String(e) }); } }}>Injecter</button></div>
          )}
          <Msg m={msg} />
        </Card>
        {pres || status.mandates.some((m) => m.entity === uid && m.role === "sporting_director") ? <CoachPanel club={d.club.uid} onChange={det.reload} /> : null}
        <ClubEleven club={d.club.uid} />
        <Card title="En bref"><div className="stat-row">
          <div className="stat"><small>Effectif</small><b>{d.squad.length}</b></div><div className="stat"><small>GEN moyen</small><b>{d.club.avg_gen}</b></div>
          <div className="stat"><small>Blessés</small><b>{d.squad.filter((p) => p.injured).length}</b></div><div className="stat"><small>Réputation</small><b>{d.club.reputation}</b></div>
          <div className="stat"><small>Buts (saison)</small><b>{d.squad.reduce((a, p) => a + p.goals, 0)}</b></div><div className="stat"><small>Solde</small><b style={{ fontSize: 15 }} className={d.club.balance_cents < 0 ? "error" : "ok"}>{d.club.balance}</b></div>
        </div></Card>
        <Card wide title={`Effectif (${d.squad.length})`}>
          <Table rows={d.squad} onRow={(p) => openPlayer(p.uid)} card={(p) => <PlayerCard p={p} />} cols={[
            { head: "Poste", cell: (p) => p.pos }, { head: "Nom", cell: (p) => <>{p.name}{p.generated && <span className="tag">généré</span>}{p.injured && <span className="tag tag-err">blessé</span>}{p.suspended > 0 && <span className="tag tag-err">suspendu</span>}</> },
            { head: "Âge", cell: (p) => p.age }, { head: "GEN", cell: (p) => <Gen v={p.gen} /> }, { head: "Pot.", cell: (p) => p.potential }, { head: "MJ", cell: (p) => p.apps }, { head: "Buts", cell: (p) => p.goals }, { head: "Salaire", cell: (p) => p.wage }, { head: "Contrat", cell: (p) => p.contract_end },
          ]} />
        </Card>
        <Card title="Palmarès du club">{hon.data?.honours.length ? <ul>{hon.data.honours.slice().reverse().map((h: any, i: number) => <li key={i}>{h[0] ? `${h[0]}/${h[0] + 1}` : "Avant 2027/2028"} : {h[1]}</li>)}</ul> : <p className="muted">Aucun titre enregistré depuis la V0.10.</p>}</Card>
        <Card title="Finances (totaux)"><Table rows={d.totals} cols={[{ head: "Nature", cell: (t) => KIND[t[0]] ?? t[0] }, { head: "Total", cell: (t) => t[1], className: "right" }]} /></Card>
        <Card title="Dernières opérations"><Table rows={d.ledger.slice(0, 20)} cols={[{ head: "Date", cell: (l) => l.date }, { head: "Libellé", cell: (l) => l.label }, { head: "Montant", cell: (l) => <span className={l.amount < 0 ? "error" : "ok"}>{eur(l.amount)}</span>, className: "right" }]} /></Card>
        <AwardsList kind="club" uid={d.club.uid} />
      </>
    );
  }
  return (
    <Card wide title="Clubs" actions={<input placeholder="Rechercher un club ou une ville…" value={q} onChange={(e) => setQ(e.target.value)} />}>
      <Table rows={list.data ?? []} onRow={(c) => setUid(c.uid)} cols={[
        { head: "Club", cell: (c) => <span className="clubcell"><Crest name={c.name} />{c.name}{c.controlled && <span className="tag tag-official">vous</span>}{c.generated && <span className="tag">généré</span>}</span> },
        { head: "Division", cell: (c) => `${c.division} ${c.group}` }, { head: "Ville", cell: (c) => c.city }, { head: "GEN moyen", cell: (c) => c.avg_gen }, { head: "Solde", cell: (c) => c.balance, className: "right" },
      ]} />
    </Card>
  );
}

// ---------- Transferts ----------
export function Transfers() {
  const { status, tick, go } = useGame();
  const rows = useLoad(() => (status?.started ? sim.transfers(200) : Promise.resolve([])), [tick, status?.date]);
  if (!status?.started) return <NotStarted />;
  return (
    <Card wide title="Transferts et prêts" actions={<button className="btn" onClick={() => go("joueurs")}>Chercher un joueur</button>}>
      <p className="muted">Fenêtres provisoires : juillet–août et janvier. L'IA des clubs recrute à chaque lundi de fenêtre ; vos offres se font depuis la fiche d'un joueur (rôle Président).</p>
      <Table rows={rows.data ?? []} empty="Aucun transfert pour l'instant." cols={[
        { head: "Date", cell: (r) => r[0].date }, { head: "Joueur", cell: (r) => <PlayerLink uid={r[0].player_uid}>{r[0].player}</PlayerLink> }, { head: "De", cell: (r) => r[1] }, { head: "Vers", cell: (r) => r[2] }, { head: "Type", cell: (r) => r[0].kind }, { head: "Montant", cell: (r) => r[3], className: "right" },
      ]} />
    </Card>
  );
}

// ---------- Finances ----------

function Spark({ pts }: { pts: number[] }) {
  if (pts.length < 2) return null;
  const lo = Math.min(...pts), hi = Math.max(...pts), W = 560, H = 90;
  const y = (v: number) => H - 8 - ((v - lo) / Math.max(1, hi - lo)) * (H - 16);
  const d = pts.map((v, i) => `${i ? "L" : "M"}${(i / (pts.length - 1)) * W},${y(v)}`).join(" ");
  return <svg viewBox={`0 0 ${W} ${H}`} style={{ width: "100%", maxWidth: 640, height: 100 }}><path d={d} fill="none" stroke="var(--accent, #3ddc97)" strokeWidth="2.5" /></svg>;
}

function ClubFinances({ club }: { club: string }) {
  const { status } = useGame();
  const st = useLoad(() => sim.financeState(club), [status?.date, club]);
  const d = st.data;
  if (!d) return <p className="muted">Chargement…</p>;
  const tile = (l: string, v: number, neg?: boolean) => <div className="stat"><small>{l}</small><b className={neg && v < 0 ? "error" : ""}>{eur(v)}</b></div>;
  const cats = (rows: any[]) => <Table rows={rows} cols={[{ head: "Catégorie", cell: (r: any) => r.cat }, { head: "Saison " + d.season, cell: (r: any) => eur(r.cents), className: "right" }]} />;
  return (
    <>
      <Card wide title={"Finances — " + d.club}>
        <div className="stat-row">
          {tile("Solde bancaire", d.balance, true)}{tile("Budget disponible", d.available)}{tile("Budget transferts", d.transfer_budget)}
          {tile("Masse salariale / an", d.payroll_year)}{tile("Revenus (saison)", d.revenue)}{tile("Dépenses (saison)", d.expense)}{tile("Résultat", d.result, true)}
        </div>
        <p className="muted">Le budget de transferts est le quart du solde (règle utilisée aussi par les clubs gérés par l'IA). Masse salariale hebdomadaire : {eur(d.payroll_week)}.</p>
        <h3>Évolution du solde</h3>
        <Spark pts={d.evolution.map((e: any) => e.balance)} />
      </Card>
      <Card title="Revenus">{cats(d.revenues)}</Card>
      <Card title="Dépenses">{cats(d.expenses)}</Card>
      <Card wide title="Par saison"><Table rows={d.seasons} cols={[{ head: "Saison", cell: (r: any) => r.season }, { head: "Revenus", cell: (r: any) => eur(r.revenue), className: "right" }, { head: "Dépenses", cell: (r: any) => eur(r.expense), className: "right" }, { head: "Résultat", cell: (r: any) => <span className={r.result < 0 ? "error" : ""}>{eur(r.result)}</span>, className: "right" }]} /></Card>
      <Card wide title="Historique des transactions"><Table rows={d.transactions} cols={[{ head: "Date", cell: (r: any) => r.date }, { head: "Nature", cell: (r: any) => r.kind }, { head: "Montant", cell: (r: any) => <span className={r.cents < 0 ? "error" : ""}>{eur(r.cents)}</span>, className: "right" }, { head: "Description", cell: (r: any) => r.label }]} /></Card>
    </>
  );
}

export function Finances({ club }: { club?: string | null }) {
  const { status, go } = useGame();
  const [tab, setTab] = useState("compte");
  const list = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [status?.date]);
  if (!status?.started) return <NotStarted />;
  const rows = (list.data ?? []).slice().sort((a, b) => b.balance_cents - a.balance_cents);
  return (
    <>
      {club ? <><div className="tabs">{[["compte", "Comptes"], ["dettes", "Dettes"]].map(([k, l]) => <button key={k} className={"tab" + (tab === k ? " active" : "")} onClick={() => setTab(k)}>{l}</button>)}</div>{tab === "dettes" ? <Debts club={club} /> : <ClubFinances club={club} />}</> : <Card wide title="Finances de votre club"><p className="muted">Activez une fonction de Président dans la barre du haut pour voir les comptes et les dettes de ce club.</p></Card>}
      <Card wide title="Finances des clubs">
        <p className="muted">Barèmes provisoires (billetterie, abonnements, droits TV, sponsors, salaires, primes) ; chaque opération est inscrite au journal du club.</p>
        <Table rows={rows} onRow={(c) => go("clubs", c.uid)} cols={[{ head: "Club", cell: (c) => c.name }, { head: "Division", cell: (c) => c.division }, { head: "Solde", cell: (c) => <span className={c.balance_cents < 0 ? "error" : ""}>{c.balance}</span>, className: "right" }]} />
      </Card>
    </>
  );
}

// ---------- Actualités ----------
export function NewsPage() {
  const { status, tick } = useGame();
  const [cat, setCat] = useState("");
  const [offset, setOffset] = useState(0);
  const rows = useLoad(() => (status?.started ? sim.news(offset, 50, cat || null) : Promise.resolve([])), [cat, offset, tick, status?.date]);
  if (!status?.started) return <NotStarted />;
  return (
    <Card wide title="Actualités" actions={<select value={cat} onChange={(e) => { setCat(e.target.value); setOffset(0); }}><option value="">Toutes</option>{["Résultats", "Transferts", "Compétitions", "Joueurs", "Institutions"].map((c) => <option key={c}>{c}</option>)}</select>}>
      {(rows.data ?? []).map((n, i) => <div key={i} className="news"><span className="snap-meta">{n.date} · {n.category}</span><div><strong>{n.title}</strong></div><div className="muted">{n.body}</div></div>)}
      <div className="pager"><button className="btn" disabled={!offset} onClick={() => setOffset(Math.max(0, offset - 50))}>‹ Plus récentes</button><button className="btn" disabled={(rows.data ?? []).length < 50} onClick={() => setOffset(offset + 50)}>Plus anciennes ›</button></div>
    </Card>
  );
}

// ---------- Historique ----------
export function History() {
  const { status, tick } = useGame();
  const a = useLoad(() => (status?.started ? sim.archives() : Promise.resolve([])), [tick]);
  const r = useLoad(() => (status?.started ? sim.records() : Promise.resolve(null)), [tick]);
  if (!status?.started) return <NotStarted />;
  const titles = new Map<string, number>();
  for (const s of (a.data ?? []) as any[]) for (const c of s.champions) titles.set(c[2], (titles.get(c[2]) ?? 0) + 1);
  const palmares = [...titles.entries()].sort((x, y) => y[1] - x[1] || x[0].localeCompare(y[0])).slice(0, 20);
  return (
    <>
      <Card title="Records — meilleurs buteurs de l'histoire"><Table rows={r.data?.scorers ?? []} cols={[{ head: "Joueur", cell: (x) => <><PlayerLink uid={x[5]}>{x[0]}</PlayerLink>{x[4] && <span className="tag">retraité</span>}</> }, { head: "Club", cell: (x) => x[1] }, { head: "Buts", cell: (x) => x[2], className: "right" }, { head: "Matchs", cell: (x) => x[3], className: "right" }]} /></Card>
      <Card title="Palmarès des clubs (titres de champion)">{palmares.length ? <Table rows={palmares} cols={[{ head: "Club", cell: (x) => x[0] }, { head: "Titres", cell: (x) => x[1], className: "right" }]} /> : <p className="muted">Aucune saison terminée.</p>}</Card>
      <Card wide title="Hall of Fame">{(r.data?.hall_of_fame ?? []).length ? <Table rows={r.data!.hall_of_fame} cols={[{ head: "Joueur", cell: (x) => <PlayerLink uid={x[4]}>{x[0]}</PlayerLink> }, { head: "Poste", cell: (x) => x[1] }, { head: "Buts", cell: (x) => x[2], className: "right" }, { head: "Matchs", cell: (x) => x[3], className: "right" }]} /> : <p className="muted">Personne pour l'instant. Critère provisoire : joueur retraité avec 150 buts ou 500 matchs.</p>}</Card>
      {!(a.data ?? []).length && <Card wide title="Historique"><p className="muted">Aucune saison terminée pour l'instant (l'archive est écrite à la validation MFA).</p></Card>}
      {(a.data ?? []).map((s: any) => (
        <Card wide key={s.season} title={`Saison ${s.season}-${s.season + 1}`}>
          <p>Coupe de Miréva : <strong>{s.cup_winner ?? "—"}</strong>{s.top_scorer && <> · meilleur buteur : {s.top_scorer[0]} ({s.top_scorer[1]}, {s.top_scorer[2]} buts)</>}</p>
          {(s.supercup || s.others?.length > 0) && <p>{s.supercup && <>SuperCoupe de Miréva : <strong>{s.supercup[0]}</strong> contre {s.supercup[1]} ({s.supercup[2]})</>}{(s.others ?? []).map((o: any) => <span key={o[0]}> · {o[0]} : <strong>{o[1]}</strong></span>)}</p>}
          <Table rows={s.champions} cols={[{ head: "Division", cell: (c: any) => `${c[0]} ${c[1]}` }, { head: "Champion", cell: (c: any) => <strong>{c[2]}</strong> }]} />
          <details><summary>Montées et descentes ({s.movements.length})</summary><Table rows={s.movements} cols={[{ head: "Club", cell: (m: any) => m[0] }, { head: "De", cell: (m: any) => m[1] }, { head: "Vers", cell: (m: any) => m[2] }, { head: "Motif", cell: (m: any) => m[3] }]} /></details>
        </Card>
      ))}
    </>
  );
}

// ---------- MFA ----------
export function Mfa() {
  const { status, role, refresh, tick, go } = useGame();
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const clubs = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [tick]);
  const moves = useLoad(() => (status?.started && status.pending.length ? sim.movements() : Promise.resolve([])), [tick, status?.pending.length]);
  const st = useLoad(() => (status?.started ? sim.mfaState() : Promise.resolve(null)), [tick]);
  const [swaps, setSwaps] = useState<Record<string, string>>({});
  const [f, setF] = useState<Record<string, string>>({});
  const v = (k: string) => f[k] ?? "";
  const set = (k: string) => (e: { target: { value: string } }) => setF({ ...f, [k]: e.target.value });
  const fx = useLoad(() => (status?.started && v("pclub") ? sim.fixtures(dayOf(status.date), dayOf(status.date) + 120, v("pclub"), 12) : Promise.resolve([])), [v("pclub"), tick]);
  if (!status?.started) return <NotStarted />;
  const ok = role === "mfa";
  const act = async (fn: () => Promise<any>, text: string) => { try { const r = await fn(); setMsg({ ok: true, text: typeof r === "string" ? r : text }); await refresh(); st.reload(); clubs.reload(); } catch (e) { setMsg({ ok: false, text: String(e) }); } };
  const all = clubs.data ?? [];
  const ClubSel = ({ k, filter }: { k: string; filter?: (c: ClubRow) => boolean }) => <select value={v(k)} onChange={set(k)}><option value="">— club —</option>{all.filter(filter ?? (() => true)).map((c) => <option key={c.uid} value={c.uid}>{c.name} ({c.division} {c.group})</option>)}</select>;
  const mvDiv = v("mvdiv") || (moves.data?.[0]?.from.replace(/ [A-Z]+$/, "") ?? "");
  const mvDivs = [...new Set((moves.data ?? []).map((m) => m.from.replace(/ [A-Z]+$/, "")))];
  const mv = (moves.data ?? []).filter((m) => m.from.replace(/ [A-Z]+$/, "") === mvDiv);
  return (
    <>
      <Card wide title="Centre de contrôle de la MFA">
        {!ok && <p className="confirm">Vous consultez en tant que « {role} ». Les décisions exigent d'activer votre fonction de Directeur de la MFA (barre du haut).</p>}
        <Msg m={msg} />
      </Card>
      <Card wide title="Montées et descentes">
        {status.pending.length === 0 ? <p className="muted">Aucune décision en attente. Les propositions arrivent à la fin de saison.</p> : <>
          <p className="muted">Pour chaque mouvement, gardez le club proposé ou choisissez un autre club du même groupe. Un club sans licence ne peut pas monter. La validation porte sur toutes les divisions.</p>
          <div className="form"><label>Division de départ<select value={mvDiv} onChange={set("mvdiv")}>{mvDivs.map((d) => <option key={d}>{d}</option>)}</select></label>
            <button className="btn primary" disabled={!ok} onClick={() => act(() => sim.mfaValidate(role, Object.entries(swaps).filter(([a, b]) => a !== b)), "Montées et descentes validées ; nouvelle saison lancée.")}>Tout valider{Object.entries(swaps).some(([a, b]) => a !== b) ? " avec mes choix" : ""}</button></div>
          <Table rows={mv} cols={[
            { head: "", cell: (m) => <ZoneIcon k={m.up ? "up" : "down"} /> },
            { head: "Club retenu", cell: (m) => <select value={swaps[m.club_uid] ?? m.club_uid} disabled={!ok} onChange={(e) => setSwaps({ ...swaps, [m.club_uid]: e.target.value })}><option value={m.club_uid}>{m.club}{m.licence ? "" : " (sans licence)"}</option>{m.alternatives.map(([u, n]) => <option key={u} value={u}>{n}</option>)}</select> },
            { head: "De", cell: (m) => m.from }, { head: "Vers", cell: (m) => m.to }, { head: "Motif", cell: (m) => m.reason },
          ]} />
        </>}
      </Card>
      <Card title="Licences">
        <div className="form"><ClubSel k="lclub" /><label>Motif<input value={v("lreason")} onChange={set("lreason")} /></label>
          <button className="btn" disabled={!ok || !v("lclub")} onClick={() => act(() => sim.licence(role, v("lclub"), false, v("lreason") || "Dossier non conforme"), "Licence retirée.")}>Retirer</button>
          <button className="btn" disabled={!ok || !v("lclub")} onClick={() => act(() => sim.licence(role, v("lclub"), true, v("lreason") || "Dossier conforme"), "Licence accordée.")}>Accorder</button></div>
        <p className="snap-meta">Sans licence : {(st.data?.no_licence ?? []).map((x) => x[1]).join(", ") || "aucun club"}.</p>
      </Card>
      <Card title="Reporter un match">
        <div className="form"><ClubSel k="pclub" />
          <select value={v("pfix")} onChange={set("pfix")}><option value="">— match —</option>{(fx.data ?? []).filter((x) => !x.score).map((x) => <option key={x.id} value={x.id}>{x.date} · {x.home} – {x.away}</option>)}</select>
          <label>Nouvelle date<input type="date" value={v("pdate")} onChange={set("pdate")} /></label>
          <button className="btn" disabled={!ok || !v("pfix") || !v("pdate")} onClick={() => act(() => sim.postpone(role, Number(v("pfix")), dayOf(v("pdate"))), "Match reporté.")}>Reporter</button></div>
      </Card>
      <Card title="Sanctionner un club">
        <div className="form"><ClubSel k="sclub" />
          <label>Points retirés<input value={v("spts") || "0"} onChange={set("spts")} /></label><label>Amende (€)<input value={v("sfine") || "0"} onChange={set("sfine")} /></label>
          <label>Interdiction de recrutement (jours)<input value={v("sban") || "0"} onChange={set("sban")} /></label><label>Motif<input value={v("sreason")} onChange={set("sreason")} /></label>
          <button className="btn primary" disabled={!ok || !v("sclub") || !v("sreason").trim()} onClick={() => act(() => sim.mfaSanction(role, v("sclub"), Number(v("spts") || 0), Number(v("sfine") || 0), Number(v("sban") || 0), v("sreason")), "Sanction appliquée et publiée.")}>Appliquer</button></div>
      </Card>
      <Card title="Rachats">
        <p className="muted">Faites passer un club sous le contrôle du groupe Genestet, ou cédez-le.</p>
        <div className="form"><ClubSel k="rclub" />
          <button className="btn" disabled={!ok || !v("rclub")} onClick={() => act(() => sim.setControl(v("rclub"), true), "Rachat enregistré.")}>Racheter</button>
          <button className="btn" disabled={!ok || !v("rclub")} onClick={() => act(() => sim.setControl(v("rclub"), false), "Club cédé.")}>Céder</button></div>
      </Card>
      <Card title="Fusions">
        <p className="muted">L'effectif et le solde du second club rejoignent le premier ; sa place est reprise par un club refondé (généré).</p>
        <div className="form"><ClubSel k="ma" /><ClubSel k="mb" /><label>Nom du club fusionné<input value={v("mname")} onChange={set("mname")} placeholder="(inchangé)" /></label>
          <button className="btn" disabled={!ok || !v("ma") || !v("mb")} onClick={() => { if (confirm("Fusionner ces deux clubs ? L'opération est définitive.")) void act(() => sim.merge(role, v("ma"), v("mb"), v("mname")), "Fusion faite."); }}>Fusionner</button></div>
      </Card>
      <Card title="Créer un club">
        <p className="muted">La pyramide compte 512 places : le nouveau club prend la place d'un club généré.</p>
        <div className="form"><ClubSel k="cslot" filter={(c) => c.generated} /><label>Nom<input value={v("cname")} onChange={set("cname")} /></label><label>Ville<input value={v("ccity")} onChange={set("ccity")} /></label>
          <label>Stade<input value={v("cstad")} onChange={set("cstad")} /></label><label>Couleurs<input value={v("ccol")} onChange={set("ccol")} /></label>
          <button className="btn" disabled={!ok || !v("cslot") || !v("cname") || !v("ccity")} onClick={() => act(() => sim.createClub(role, v("cslot"), v("cname"), v("ccity"), v("cstad"), v("ccol")), "Club créé.")}>Créer</button></div>
      </Card>
      <Card title="Quotas européens">
        <p className="muted">Places européennes par division. Elles s'appliquent au prochain tirage européen.</p>
        <div className="form"><select value={v("qdiv")} onChange={set("qdiv")}><option value="">— division —</option>{status.divisions.map((d) => <option key={d[0]} value={d[0]}>{d[1]}</option>)}</select>
          <label>Places<input value={v("qn")} onChange={set("qn")} inputMode="numeric" /></label>
          <button className="btn" disabled={!ok || !v("qdiv") || v("qn") === ""} onClick={() => act(() => sim.quota(role, v("qdiv"), Number(v("qn"))), "Quota enregistré.")}>Enregistrer</button></div>
        <p className="snap-meta">{(st.data?.quotas ?? []).map(([d, n]) => `${status.divisions.find((x) => x[0] === d)?.[1] ?? d} : ${n}`).join(" · ") || "Aucun quota défini."}</p>
      </Card>
      <Card wide title="Dossiers d'enquête"><p className="muted">Les enquêtes ont leur propre page : pièces, analyse de l'IA, risques et décision.</p><button className="btn primary" onClick={() => go("enquetes")}>Ouvrir les dossiers</button></Card>
    </>
  );
}

// ---------- Entraîneurs ----------
export function Coaches() {
  const { status, go } = useGame();
  const list = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [status?.date]);
  if (!status?.started) return <NotStarted />;
  return <Card wide title="Entraîneurs"><p className="muted">Consultez l'entraîneur sur la fiche de chaque club. Mouvements d'entraîneurs : non développés.</p><Table rows={list.data ?? []} onRow={(c) => go("clubs", c.uid)} cols={[{ head: "Club", cell: (c) => c.name }, { head: "Division", cell: (c) => c.division }]} /></Card>;
}

// ---------- Éditeurs ----------
export function Editors() {
  const { role, go } = useGame();
  return <Card wide title="Éditeur EFL"><p>Ouvrez la fiche d'un joueur : avec le rôle <strong>EFL Manager</strong>, ses 6 attributs et son potentiel sont modifiables. Le GEN est recalculé et le joueur marqué « édité » ; la progression ne l'écrase plus.</p>{role !== "efl_manager" && <p className="confirm">Rôle actif : {role}. Passez en EFL Manager dans la barre du haut.</p>}<button className="btn primary" onClick={() => go("joueurs")}>Aller aux joueurs</button></Card>;
}

// ---------- Export ----------
export async function downloadExport(what: string) {
  const json = await sim.exportJson(what);
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([json], { type: "application/json" }));
  a.download = `mireva-${what}.json`;
  a.click();
}

// ---------- Bandeau du club principal ----------
export function Crest({ name, big }: { name: string; big?: boolean }) {
  const h = hueOf(name);
  const ini = name.replace(/^(AS|FC|SC|US|Union|Racing|Sporting|Entente|Académie Sportive de|Athletic)\s+/i, "").split(/[\s'’-]+/).filter(Boolean).slice(0, 2).map((w) => w[0]).join("").toUpperCase();
  return <span className={"crest" + (big ? " big" : "")} style={{ background: `linear-gradient(150deg, hsl(${h} 70% 55%), hsl(${(h + 40) % 360} 65% 30%))` }}>{ini}</span>;
}
function ClubHero({ status, active, clubs, next, go }: { status: SimStatus; active: string | null; clubs: ClubRow[]; next?: FixtureOut; go: (p: string, x?: string) => void }) {
  const [uid, name] = status.controlled.find(([u]) => u === active) ?? status.controlled[0] ?? [];
  const c = clubs.find((x) => x.uid === uid);
  if (!uid) return null;
  return (
    <section className="card wide hero club-hero">
      <Crest name={name} big />
      <div>
        <h1>{name}</h1>
        <div className="sub">{c ? `${c.division} · groupe ${c.group} · ${c.city}` : ""} · saison {status.season}-{status.season + 1}</div>
        <div className="chips">{c && <><span className="chip">GEN moyen {c.avg_gen}</span><span className="chip">Réputation {c.reputation}</span><span className="chip">Solde {c.balance}</span></>}</div>
      </div>
      <div className="next">
        <small>Prochain match</small>
        {next ? <><span className="versus"><Crest name={next.home} /><em>VS</em><Crest name={next.away} /></span><b>{next.home} – {next.away}</b><span>{next.date} · {next.competition}</span></> : <span className="muted">Aucun match prévu</span>}
        <button className="btn" onClick={() => go("clubs", uid)}>Voir le club ›</button>
      </div>
    </section>
  );
}

const KIND: Record<string, string> = { abonnements: "Abonnements", staff: "Salaires du staff", infrastructures: "Entretien des infrastructures", primes_joueurs: "Primes et bonus", primes_europe: "Primes européennes", billetterie: "Billetterie", droits_tv: "Droits TV", merchandising: "Produits dérivés", salaires: "Salaires", solde_initial: "Solde initial", sponsors: "Sponsors", injection: "Apports du propriétaire", primes: "Primes", interets_dette: "Intérêts de la dette", remboursement_dette: "Remboursement de la dette", arrondi: "Arrondi à l'euro", transferts: "Transferts", indemnite: "Indemnités", amende: "Amendes" };

export function ZoneIcon({ k }: { k?: string }) {
  if (!k) return <span className="zone" />;
  const [t, c] = k === "up" ? ["▲", "zone-up"] : k === "down" ? ["▼", "zone-down"] : ["⚔", "zone-po"];
  return <span className={"zone " + c} title={k === "up" ? "Montée" : k === "down" ? "Descente" : "Barrage"}>{t}</span>;
}


// ---------- Coupes d'Europe ----------
export function Europe() {
  const { status } = useGame();
  const st = useLoad(() => (status?.started ? sim.euroState() : Promise.resolve(null)), [status?.date]);
  const [cup, setCup] = useState(0);
  if (!status?.started) return <NotStarted />;
  const cups: any[] = st.data?.cups ?? [];
  const c = cups[cup];
  const sc = st.data?.supercup;
  return (<>
    {(sc || (st.data?.supercups ?? []).length > 0) && <Card wide title="SuperCoupe de l'UEFA">
      {sc && <p><strong>{sc.home}</strong> – <strong>{sc.away}</strong> · {sc.date}{sc.score ? <> · <strong>{sc.score[0]}-{sc.score[1]}</strong>{sc.score[2] ? ` (${sc.score[2][0]}-${sc.score[2][1]} t.a.b.)` : ""}</> : " · à jouer"}</p>}
      {(st.data?.supercups ?? []).map((x: any) => <p key={x[0]} className="muted">{x[0]} : {x[1]} vainqueur de {x[2]} ({x[3]})</p>)}
    </Card>}
    <Card wide title="Coupes d'Europe">
      <div className="form">{cups.map((x, i) => <button key={x.cup} className={"btn" + (i === cup ? " primary" : "")} onClick={() => setCup(i)}>{x.name}</button>)}</div>
      {!c ? <p className="muted">Aucune compétition européenne cette saison.</p> : <>
        <p>Saison {c.season} — étape : <strong>{c.stage}</strong>{c.winner ? <> — vainqueur : <strong>{c.winner}</strong></> : null}. Les clubs de Miréva sont en gras.</p>
        <Table rows={c.table} cols={[
          { head: "#", cell: (r: any) => r.rank },
          { head: "Club", cell: (r: any) => r.mireva ? <strong>{r.name}</strong> : r.name },
          { head: "Pays", cell: (r: any) => r.country },
          { head: "J", cell: (r: any) => r.p }, { head: "G", cell: (r: any) => r.w }, { head: "N", cell: (r: any) => r.d }, { head: "P", cell: (r: any) => r.l },
          { head: "Diff", cell: (r: any) => r.gf - r.ga }, { head: "Pts", cell: (r: any) => <strong>{r.pts}</strong> },
        ]} />
        <p className="muted">Phase de ligue : les {c.direct} premiers sont qualifiés directs, puis barrages jusqu'à la {c.playoff}e place, puis tours à élimination directe aller-retour et finale. {c.table.length} clubs engagés.</p>
        <EuroExtra key={c.cup} x={c.extra} />
      </>}
    </Card>
    <BallonPanel years={st.data?.ballon ?? []} />
  </>);
}

// ---------- Centre de formation ----------
export function Academy({ club }: { club: string | null }) {
  const { status } = useGame();
  const [tick, setTick] = useState(0);
  const [msg, setMsg] = useState("");
  const [amount, setAmount] = useState(500000);
  const st = useLoad(() => (status?.started && club ? sim.academyState(club) : Promise.resolve(null)), [status?.date, club, tick]);
  if (!status?.started) return <NotStarted />;
  if (!club) return <Card wide title="Centre de formation"><p>Choisissez un club contrôlé dans la barre du haut.</p></Card>;
  const d = st.data;
  if (!d) return null;
  const act = async (f: () => Promise<string>) => { try { setMsg(await f()); } catch (e) { setMsg(String(e)); } setTick((t) => t + 1); };
  const cols = (promo: boolean) => [
    { head: "Joueur", cell: (p: any) => <PlayerLink uid={p.uid}>{p.name}</PlayerLink> }, { head: "Âge", cell: (p: any) => p.age }, { head: "Poste", cell: (p: any) => p.pos },
    { head: "GEN", cell: (p: any) => p.gen }, { head: "POT", cell: (p: any) => p.potential },
    { head: "M", cell: (p: any) => p.apps }, { head: "B", cell: (p: any) => p.goals }, { head: "PD", cell: (p: any) => p.assists },
    { head: "CS", cell: (p: any) => p.clean }, { head: "Note", cell: (p: any) => p.rating ? p.rating.toFixed(1) : "–" },
    ...(promo ? [{ head: "", cell: (p: any) => <button className="btn" onClick={() => void act(() => sim.academyPromote(p.uid))}>Promouvoir</button> }] : []),
  ];
  return (
    <>
      <Card wide title={"Centre de formation — " + d.club}>
        <p>Qualité du centre : <strong>{d.quality}</strong> / 99. Un point coûte {d.point_cost.toLocaleString("fr-FR")} € (valeur provisoire).</p>
        <div className="form"><input type="number" value={amount} step={100000} onChange={(e) => setAmount(Number(e.target.value))} /><button className="btn primary" onClick={() => void act(() => sim.academyInvest(club, amount))}>Investir (€)</button></div>
        {msg && <p className="confirm">{msg}</p>}
        <p className="muted">Les matchs de jeunes sont « artificiels » : seules les statistiques des joueurs sont conservées. À 20 ans, un joueur non promu quitte le club.</p>
      </Card>
      {[19, 17].map((t) => <Card key={t} wide title={"U" + t}><Table rows={d.players.filter((p: any) => p.team === t)} cols={cols(d.controlled)} /></Card>)}
    </>
  );
}


// ---------- Formation (composition tactique) ----------
export function Formation({ club, onChange }: { club: string | null; onChange?: (lineup: any, changed: boolean) => void }) {
  const { status, role } = useGame();
  const [tick, setTick] = useState(0);
  const st = useLoad(() => (status?.started && club ? sim.lineupState(club) : Promise.resolve(null)), [status?.date, club, tick]);
  const [lu, setLu] = useState<any>(null);
  const [sel, setSel] = useState<number | null>(null);
  const [msg, setMsg] = useState("");
  const d = st.data;
  useEffect(() => { if (d) { setLu(d.current); setSel(null); } }, [d]);
  useEffect(() => { if (lu && d) onChange?.(lu, JSON.stringify(lu) !== JSON.stringify(d.current)); }, [lu, d]);
  if (!status?.started) return <NotStarted />;
  if (!club) return <Card wide title="Formation"><p>Cette page est réservée aux fonctions de <strong>Président</strong>, d'<strong>Entraîneur</strong> et de <strong>Sélectionneur</strong> : activez-en une dans la barre du haut.</p></Card>;
  if (!d || !lu) return null;
  const byUid: Record<string, any> = Object.fromEntries(d.squad.map((p: any) => [p.uid, p]));
  const xi: [string, string][] = lu.xi;
  const inXi = new Set(xi.map((x) => x[0]));
  const bench: string[] = lu.bench;
  const lay = d.layout[lu.formation] ?? { slots: [], style: "", mods: [1, 1, 1] };
  const pct = (v: number) => `${v >= 1 ? "+" : "−"}${Math.abs(Math.round((v - 1) * 100))} %`;
  const upd = (patch: any) => setLu({ ...lu, ...patch });
  const place = (uid: string) => {
    if (sel === null) { // sans poste choisi : bascule remplaçant
      if (inXi.has(uid)) return;
      upd({ bench: bench.includes(uid) ? bench.filter((b) => b !== uid) : bench.length < 9 ? [...bench, uid] : bench });
      return;
    }
    const n = xi.map((x) => [...x] as [string, string]);
    const cur = n.findIndex((x) => x[0] === uid);
    if (cur >= 0) { const t = n[sel][0]; n[sel][0] = uid; n[cur][0] = t; }
    else n[sel][0] = uid;
    upd({ xi: n, bench: bench.filter((b) => b !== uid) });
    setSel(null);
  };
  const clickSlot = (i: number) => {
    if (sel === null) return setSel(i);
    if (sel === i) return setSel(null);
    const n = xi.map((x) => [...x] as [string, string]);
    const t = n[sel][0]; n[sel][0] = n[i][0]; n[i][0] = t;
    upd({ xi: n }); setSel(null);
  };
  const changeFormation = (f: string) => {
    const slots: string[] = d.slots[f];
    const pool = xi.map((x) => byUid[x[0]]);
    const used = new Set<string>();
    const n: [string, string][] = slots.map((s) => {
      const best = pool.filter((p) => !used.has(p.uid) && (s === "G") === (p.pos === "G")).sort((a, b) => b.fit[s] * b.gen - a.fit[s] * a.gen)[0] ?? pool.find((p) => !used.has(p.uid));
      used.add(best.uid);
      return [best.uid, s];
    });
    upd({ formation: f, xi: n });
  };
  const act = async (f: () => Promise<any>, ok?: string) => { try { const r = await f(); setMsg(ok ?? (typeof r === "string" ? r : "Fait.")); } catch (e) { setMsg(String(e)); } setTick((t) => t + 1); };
  const pickRole = (key: string, label: string) => (
    <label className="field"><span>{label}</span>
      <select value={lu[key] ?? ""} onChange={(e) => upd({ [key]: e.target.value || null })}>
        <option value="">—</option>{xi.map((x) => <option key={x[0]} value={x[0]}>{byUid[x[0]]?.name}</option>)}
      </select></label>
  );
  const status_of = (p: any) => inXi.has(p.uid) ? "Titulaire" : bench.includes(p.uid) ? "Remplaçant" : "Tribune";
  return (
    <>
      <Card wide title={"Formation — " + d.club}>
        <div className="form">
          <label className="field"><span>Dispositif</span><select value={lu.formation} onChange={(e) => changeFormation(e.target.value)}>{d.formations.map((f: string) => <option key={f}>{f}</option>)}</select></label>
          <label className="field"><span>Nom de la composition</span><input value={lu.name} onChange={(e) => upd({ name: e.target.value })} /></label>
          <button className="btn" onClick={() => void sim.lineupAuto(club, lu.formation).then((l) => { setLu(l); setMsg("Composition automatique proposée (non enregistrée)."); })}>Composition auto</button>
          <button className="btn primary" onClick={() => void act(() => sim.lineupSave(role, club, lu))}>Enregistrer et activer</button>
        </div>
        {msg && <p className="confirm">{msg}</p>}
        <p className="muted">Cliquez un poste sur le terrain puis un joueur de la liste pour le placer (ou un autre poste pour échanger). Sans poste choisi, cliquer un joueur le met sur le banc. Un joueur hors de son poste naturel perd en efficacité (pourcentage affiché).</p>
        <p><strong>{lay.style}</strong> <span className="muted">Effet : attaque {pct(lay.mods[0])}, milieu {pct(lay.mods[1])}, défense {pct(lay.mods[2])}.</span></p>
        <Pitch slots={xi.map((x) => x[1])} layout={lay.slots} selected={sel} onClick={clickSlot} render={(i) => { const p = byUid[xi[i]?.[0]]; const fit = p ? p.fit[xi[i][1]] : 100; return <><span>{p ? p.name.split(" ").slice(-1)[0] : "—"}{lu.captain === p?.uid && " ©"}</span><small>{p ? p.gen : ""}{fit < 100 && <span className="warn"> · {fit}%</span>}{p && (p.injured || p.suspended) ? " ⚠" : ""}</small><small>{lay.slots[i]?.role}</small></>; }} />
        <div className="form">{pickRole("captain", "Capitaine")}{pickRole("penalties", "Penalties")}{pickRole("free_kicks", "Coups francs")}{pickRole("corners", "Corners")}</div>
      </Card>
      <Card wide title="Effectif">
        <Table rows={d.squad.slice().sort((a: any, b: any) => (inXi.has(b.uid) ? 1 : 0) - (inXi.has(a.uid) ? 1 : 0) || b.gen - a.gen)} onRow={(p: any) => place(p.uid)} cols={[
          { head: "Joueur", cell: (p: any) => <PlayerLink uid={p.uid}>{p.name}</PlayerLink> }, { head: "Profil", cell: (p: any) => p.profile }, { head: "Poste", cell: (p: any) => p.pos }, { head: "Secondaires", cell: (p: any) => p.alt.length ? p.alt.join(", ") : "—" }, { head: "GEN", cell: (p: any) => p.gen }, { head: "POT", cell: (p: any) => p.potential },
          { head: "Forme", cell: (p: any) => p.form }, { head: "Fatigue", cell: (p: any) => p.fatigue },
          { head: "Statut", cell: (p: any) => status_of(p) },
          { head: "Disponibilité", cell: (p: any) => p.injured ? <span className="error">Blessé</span> : p.suspended ? <span className="error">Suspendu</span> : "Disponible" },
          { head: "Sur le terrain", cell: (p: any) => { const x = xi.find((q) => q[0] === p.uid); return x ? x[1] : "—"; } },
        ]} />
      </Card>
      <Card wide title="Compositions enregistrées">
        {d.saved.length === 0 ? <p className="muted">Aucune pour l'instant : l'équipe est composée automatiquement tant que vous n'en enregistrez pas.</p> :
          <div className="form">{d.saved.map((n: string) => <span key={n} className="chip">{n}{d.active === n ? " (active)" : ""} <button className="link" onClick={() => void act(() => sim.lineupActivate(club, n), "Composition activée.")}>activer</button> <button className="link" onClick={() => void act(() => sim.lineupDelete(club, n), "Composition supprimée.")}>supprimer</button></span>)}</div>}
      </Card>
    </>
  );
}

// ---------- Avant-match ----------
/** Dernier réglage avant un match regardé en 2D : dispositif, titulaires et banc. */
export function PreMatch({ fixture, club, edit, onPlay }: { fixture: FixtureOut; club: string; edit: boolean; onPlay: (watch: boolean) => void }) {
  const { role } = useGame();
  const lineup = useRef<{ lu: any; changed: boolean } | null>(null);
  const [error, setError] = useState("");
  const play = async (watch: boolean) => {
    try { if (edit && lineup.current?.changed) await sim.lineupSave(role, club, lineup.current.lu); onPlay(watch); } catch (e) { setError(String(e)); }
  };
  return (
    <>
      <Card wide title={`Avant-match — ${fixture.home} – ${fixture.away}`}>
        <p className="muted">{fixture.competition} · {fixture.date}</p>
        <p>{edit ? "Réglez votre dispositif, vos titulaires et votre banc ci-dessous, puis lancez le match." : "Vos fonctions ne permettent pas de modifier la composition."}</p>
        <div className="form"><button className="btn primary" onClick={() => void play(true)}>Lancer le match en 2D</button><button className="btn" onClick={() => void play(false)}>Simuler sans regarder</button></div>
        {error && <p className="error">{error}</p>}
      </Card>
      {edit && <Formation club={club} onChange={(lu, changed) => { lineup.current = { lu, changed }; }} />}
    </>
  );
}
