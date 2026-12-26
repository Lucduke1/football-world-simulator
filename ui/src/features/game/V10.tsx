import { useEffect, useState, type ReactNode } from "react";
import { sim, ATTR_LABELS, type PlayerOut } from "../../ipc/sim";
import { useMode } from "../../theme/mode";
import { Radar } from "../../theme/art";
import { Card, Gen, Table, useLoad } from "../../components/ui";
import { fr, type Role } from "../../i18n/fr";
import { useGame } from "./nav";
import { Crest, NotStarted } from "./Pages";

export const eur = (cents: number) => Math.round(cents / 100).toLocaleString("fr-FR") + " €";
const sn = (s: number) => `${s}/${s + 1}`;

/** Nom de joueur cliquable : ouvre sa fiche depuis n'importe quel écran. */
export function PlayerLink({ uid, children }: { uid?: string | null; children: ReactNode }) {
  const { openPlayer } = useGame();
  if (!uid) return <>{children}</>;
  return <button className="link" title="Ouvrir la fiche du joueur" onClick={(e) => { e.stopPropagation(); openPlayer(uid); }}>{children}</button>;
}

const Tabs = ({ items, value, onChange }: { items: [string, string][]; value: string; onChange: (k: string) => void }) => (
  <div className="tabs" role="tablist">{items.map(([k, l]) => <button key={k} role="tab" aria-selected={k === value} className={"tab" + (k === value ? " active" : "")} onClick={() => onChange(k)}>{l}</button>)}</div>
);
const Stat = ({ l, v, bad }: { l: string; v: ReactNode; bad?: boolean }) => <div className="stat"><small>{l}</small><b className={bad ? "error" : ""}>{v}</b></div>;

// ---------- Mes fonctions (multi-gestion) ----------
export function MandatePicker({ clubs, nations, list, onChange }: { clubs: { uid: string; name: string; division: string; group: string; city: string }[]; nations: [string, string][]; list: [string, string][]; onChange: (l: [string, string][]) => void }) {
  const [role, setRole] = useState("president");
  const [q, setQ] = useState("");
  const org = role === "mfa" || role === "efl_manager";
  const nat = role === "national_coach";
  const has = (r: string, e: string) => list.some((x) => x[0] === r && x[1] === e);
  const toggle = (e: string) => onChange(has(role, e) ? list.filter((x) => !(x[0] === role && x[1] === e)) : [...list, [role, e]]);
  const name = (e: string) => clubs.find((c) => c.uid === e)?.name ?? nations.find((n) => n[0] === e)?.[1] ?? "MFA";
  const low = q.toLowerCase();
  const options = nat ? nations.filter((n) => n[1].toLowerCase().includes(low)).map((n) => ({ uid: n[0], label: n[1], sub: "Sélection nationale" }))
    : clubs.filter((c) => (c.name + " " + c.city).toLowerCase().includes(low)).map((c) => ({ uid: c.uid, label: c.name, sub: `${c.division} ${c.group} · ${c.city}` }));
  return (
    <>
      <p className="muted">Choisissez une fonction, puis cochez une ou plusieurs entités. Vous pouvez cumuler les fonctions.</p>
      <div className="tabs">{["president", "sporting_director", "coach", "national_coach", "mfa", "efl_manager"].map((r) => <button key={r} className={"tab" + (r === role ? " active" : "")} onClick={() => { setRole(r); setQ(""); }}>{fr.roles[r as Role]} {list.filter((x) => x[0] === r).length > 0 && <span className="tag">{list.filter((x) => x[0] === r).length}</span>}</button>)}</div>
      {org ? <label className="check"><input type="checkbox" checked={has(role, "MFA")} onChange={() => toggle("MFA")} /> Exercer la fonction {fr.roles[role as Role]}</label> : <>
        <input placeholder={nat ? "Rechercher un pays" : "Rechercher un club ou une ville"} value={q} onChange={(e) => setQ(e.target.value)} />
        <div className="picklist">{options.slice(0, 80).map((o) => <label key={o.uid} className={"check pick" + (has(role, o.uid) ? " on" : "")}><input type="checkbox" checked={has(role, o.uid)} onChange={() => toggle(o.uid)} /> {o.label} <span className="muted">· {o.sub}</span></label>)}</div>
      </>}
      <h3>Responsabilités choisies ({list.length})</h3>
      <div className="chips">{list.length === 0 ? <span className="muted">Aucune pour l'instant.</span> : list.map((x) => <span key={x.join()} className="chip">{fr.roles[x[0] as Role]} · {name(x[1])} <button className="link" aria-label="Retirer" onClick={() => onChange(list.filter((y) => y !== x))}>✕</button></span>)}</div>
    </>
  );
}

export function Mandates() {
  const { status, refresh, setMandate, mandate, go, tick } = useGame();
  const [msg, setMsg] = useState("");
  const [add, setAdd] = useState<[string, string][]>([]);
  const st = useLoad(() => (status?.started ? sim.mandates() : Promise.resolve(null)), [tick, status?.date]);
  const clubs = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [status?.season]);
  if (!status?.started) return <NotStarted />;
  const list: any[] = st.data?.mandates ?? [];
  const act = async (f: () => Promise<any>) => { try { setMsg(String(await f())); } catch (e) { setMsg(String(e)); } await refresh(); st.reload(); };
  return (
    <>
      <Card wide title={`Mes fonctions (${list.length})`}>
        <p className="muted">Chaque entité garde ses propres finances, effectifs, messages et décisions. L'entité active, choisie ici ou dans la barre du haut, adapte les menus.</p>
        {msg && <p className="confirm">{msg}</p>}
        <div className="tiles">{list.map((m) => (
          <div key={m.id} className={"tile mandate" + (m.id === mandate?.id ? " on" : "")}>
            <Crest name={m.name} /><div><b>{m.name}</b><small>{m.role_name} · {m.detail}</small><small className="muted">{m.next ? `Prochain match : ${m.next}` : `Depuis le ${m.since}`}{m.balance !== null && ` · ${eur(m.balance)}`}{m.unread > 0 && ` · ${m.unread} message(s)`}</small></div>
            <div className="form"><button className="btn primary" disabled={m.id === mandate?.id} onClick={() => setMandate(m.id)}>{m.id === mandate?.id ? "Active" : "Activer"}</button>
              <button className="btn" onClick={() => { if (confirm(`Quitter la fonction ${m.role_name} (${m.name}) ? L'IA la reprendra.`)) void act(() => sim.mandateRemove(m.id)); }}>Quitter</button></div>
          </div>))}</div>
      </Card>
      <Card wide title="Ajouter des responsabilités">
        <MandatePicker clubs={clubs.data ?? []} nations={st.data?.nations ?? []} list={add} onChange={setAdd} />
        <div className="form"><button className="btn primary" disabled={!add.length} onClick={() => void act(async () => { const out: string[] = []; for (const [r, e] of add) out.push(await sim.mandateAdd(r, e)); setAdd([]); return out.join(" "); })}>Prendre ces fonctions</button><button className="btn" onClick={() => go("accueil")}>Accueil</button></div>
      </Card>
    </>
  );
}

// ---------- Dossiers d'enquête ----------
const riskClass = (n: number, max = 100) => (n / max >= 0.6 ? "error" : n / max >= 0.35 ? "warn" : "ok");
export function Cases({ param }: { param?: string }) {
  const { status, role, refresh, tick } = useGame();
  const [id, setId] = useState<number | null>(param ? Number(param) : null);
  const [n, setN] = useState(0);
  const [msg, setMsg] = useState("");
  const [open, setOpen] = useState<any>({ club: "", subject: "" });
  const [f, setF] = useState<any>({ decision: "", motive: "", points: 0, fine: 0, ban: 0, licence: false });
  const st = useLoad(() => (status?.started ? sim.cases(id) : Promise.resolve(null)), [id, n, tick, status?.date]);
  const clubs = useLoad(() => (status?.started ? sim.clubs("") : Promise.resolve([])), [status?.season]);
  useEffect(() => { setF({ decision: "", motive: "", points: 0, fine: 0, ban: 0, licence: false }); }, [id]);
  if (!status?.started) return <NotStarted />;
  const d = st.data; const c = d?.current;
  const can = !!d?.can && role === "mfa";
  const act = async (fn: () => Promise<any>) => { try { const r = await fn(); setMsg(r == null ? "" : String(r)); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  if (c && id !== null) {
    const a = c.analysis; const unread = c.pieces.filter((p: any) => !p.read).length; const decided = !!c.decision;
    const DEC: [string, string][] = [["classer", "Classer sans suite"], ["administratif", "Décision administrative (avertissement, licence)"], ["disciplinaire", "Décision disciplinaire (points, amende, interdiction)"], ["transmettre", "Transmettre à une autre instance"]];
    return (
      <>
        <Card wide title={`Dossier n° ${c.id} · ${c.club}`} actions={<button className="btn" onClick={() => { setId(null); setMsg(""); }}>‹ Tous les dossiers</button>}>
          <p><strong>{c.subject}</strong>. {c.question}</p>
          <div className="stat-row"><Stat l="Nature" v={c.kind} /><Stat l="Ouvert le" v={c.opened} /><Stat l="État" v={c.status} /><Stat l="Pièces consultées" v={`${c.pieces.length - unread} / ${c.pieces.length}`} /><Stat l="Montant en cause" v={eur(c.amount)} /></div>
          {!can && <p className="confirm">Consultation seule : activez votre fonction de Directeur de la MFA pour instruire ce dossier.</p>}
          {msg && <p className="confirm">{msg}</p>}
          {c.waiting && <p className="confirm">{c.waiting.action} en cours, résultat attendu le {c.waiting.until}. Avancez le temps pour le recevoir.</p>}
          {c.outcome && <p className="confirm">Suites : {c.outcome}</p>}
        </Card>
        <Card title={`Pièces du dossier${unread ? ` (${unread} à lire)` : ""}`}>
          {c.pieces.map((p: any) => <details key={p.id} open={p.read || undefined} className="piece"><summary><span className="tag">{p.kind}</span> <strong>{p.title}</strong> <span className="muted">· {p.source} · {p.date}</span></summary>
            {p.read ? <><p>{p.text}</p><p className="snap-meta">Fiabilité estimée de la source : {p.reliability} %</p></> : <button className="btn" disabled={!can} onClick={() => void act(() => sim.caseRead(c.id, p.id))}>Consulter cette pièce</button>}</details>)}
        </Card>
        <Card title="Analyse de l'IA">
          <p>Risque estimé : <strong className={riskClass(a.risk)}>{a.risk_label} ({a.risk}/100)</strong></p>
          <p>{a.summary}</p>
          <h3>Éléments suspects</h3><ul>{a.suspicious.length ? a.suspicious.map((x: string, i: number) => <li key={i}>{x}</li>) : <li className="muted">Aucun à ce stade.</li>}</ul>
          <h3>Incohérences relevées</h3><ul>{a.inconsistencies.map((x: string, i: number) => <li key={i}>{x}</li>)}</ul>
          <h3>Ce qui manque</h3><ul>{a.gaps.map((x: string, i: number) => <li key={i}>{x}</li>)}</ul>
          <p className="snap-meta">Cette analyse avertit et explique. Elle ne décide jamais à votre place, et elle peut se tromper.</p>
        </Card>
        <Card title="Risques"><Table rows={a.risks} cols={[{ head: "Domaine", cell: (r: any) => r.domain }, { head: "Niveau", cell: (r: any) => <span className={r.level >= 3 ? "error" : r.level === 2 ? "warn" : "ok"}>{["Faible", "Faible", "Moyen", "Élevé", "Très élevé"][r.level] ?? r.level}</span> }, { head: "Pourquoi", cell: (r: any) => r.text }]} /></Card>
        <Card title="Si vous vous trompez"><Table rows={a.consequences} cols={[{ head: "Décision", cell: (r: any) => r[0] }, { head: "Conséquence possible", cell: (r: any) => r[1] }]} /></Card>
        {!decided && <Card title="Poursuivre l'instruction">
          <div className="form">{c.actions.map((x: any) => <button key={x.key} className="btn" disabled={!can || !!c.waiting || x.done} onClick={() => void act(() => sim.caseAction(c.id, x.key))}>{x.label} ({x.days} j){x.done ? " ✓" : ""}</button>)}</div>
          <p className="snap-meta">Chaque acte prend du temps et apporte de nouvelles pièces.</p></Card>}
        {!decided && <Card title="Votre décision">
          {unread > 0 && <p className="confirm">Consultez encore {unread} pièce(s) avant de pouvoir décider.</p>}
          {DEC.map(([k, l]) => <label key={k} className="check"><input type="radio" name="dec" checked={f.decision === k} onChange={() => setF({ ...f, decision: k })} /> {l}</label>)}
          {f.decision === "disciplinaire" && <div className="form"><label>Points retirés<input type="number" min={0} value={f.points} onChange={(e) => setF({ ...f, points: Number(e.target.value) })} /></label><label>Amende (€)<input type="number" min={0} value={f.fine} onChange={(e) => setF({ ...f, fine: Math.round(Number(e.target.value)) })} /></label><label>Interdiction de recrutement (jours)<input type="number" min={0} value={f.ban} onChange={(e) => setF({ ...f, ban: Number(e.target.value) })} /></label></div>}
          {f.decision === "administratif" && <label className="check"><input type="checkbox" checked={f.licence} onChange={(e) => setF({ ...f, licence: e.target.checked })} /> Retirer la licence (le club ne peut plus monter)</label>}
          <label className="field"><span>Motif (obligatoire)</span><textarea rows={3} value={f.motive} onChange={(e) => setF({ ...f, motive: e.target.value })} /></label>
          <button className="btn primary" disabled={!can || unread > 0 || !!c.waiting || !f.decision || !f.motive.trim()} onClick={() => { if (confirm("Rendre cette décision ? Elle est publiée et ne peut pas être annulée.")) void act(() => sim.caseDecide(c.id, f)); }}>Rendre la décision</button>
        </Card>}
        <Card title="Journal du dossier"><ul>{c.log.slice().reverse().map((l: any, i: number) => <li key={i}><span className="muted">{l[0]}</span> {l[1]}</li>)}</ul></Card>
      </>
    );
  }
  return (
    <>
      <Card wide title="Dossiers d'enquête">
        <div className="stat-row"><Stat l="À décider" v={(d?.cases ?? []).filter((x: any) => x.status === "à décider").length} /><Stat l="Confiance envers la MFA" v={`${d?.trust ?? 0} / 100`} bad={(d?.trust ?? 70) < 45} /></div>
        <p className="muted">La confiance baisse avec les mauvaises décisions et fait varier les droits télévisés de tous les clubs.</p>
        {msg && <p className="confirm">{msg}</p>}
        <Table rows={d?.cases ?? []} empty="Aucun dossier. De nouvelles affaires arrivent en cours de saison." onRow={(x: any) => setId(x.id)} cols={[{ head: "N°", cell: (x: any) => x.id }, { head: "Club", cell: (x: any) => x.club }, { head: "Affaire", cell: (x: any) => x.subject }, { head: "Ouvert le", cell: (x: any) => x.opened }, { head: "Pièces lues", cell: (x: any) => `${x.read}/${x.pieces_count}` }, { head: "Risque (IA)", cell: (x: any) => <span className={riskClass(x.risk)}>{x.risk_label}</span> }, { head: "État", cell: (x: any) => x.waiting ? `${x.waiting.action} jusqu'au ${x.waiting.until}` : x.status }]} />
      </Card>
      {can && <Card wide title="Ouvrir une enquête"><div className="form"><select value={open.club} onChange={(e) => setOpen({ ...open, club: e.target.value })}><option value="">Choisir un club</option>{(clubs.data ?? []).map((x) => <option key={x.uid} value={x.uid}>{x.name} ({x.division} {x.group})</option>)}</select><label>Objet (facultatif)<input value={open.subject} onChange={(e) => setOpen({ ...open, subject: e.target.value })} /></label><button className="btn" disabled={!open.club} onClick={() => void act(async () => { const i = await sim.caseOpen(open.club, open.subject); setId(i); return "Enquête ouverte."; })}>Ouvrir</button></div></Card>}
      {(d?.old ?? []).length > 0 && <Card wide title="Anciens dossiers (avant la V0.10)"><Table rows={d.old} cols={[{ head: "N°", cell: (x: any) => x.id }, { head: "Club", cell: (x: any) => x.club }, { head: "Objet", cell: (x: any) => x.subject }, { head: "Conclusion", cell: (x: any) => x.outcome ?? "non conclu" }]} /></Card>}
    </>
  );
}

// ---------- Dettes ----------
export function Debts({ club }: { club: string }) {
  const { status, refresh } = useGame();
  const [n, setN] = useState(0);
  const [msg, setMsg] = useState("");
  const [amt, setAmt] = useState<Record<number, string>>({});
  const st = useLoad(() => sim.debts(club), [club, status?.date, n]);
  const d = st.data;
  if (!d) return st.error ? <Card wide title="Dettes"><p className="error">{st.error}</p></Card> : null;
  const repay = async (id: number) => { try { setMsg(await sim.debtRepay(club, id, Math.round(Number(amt[id])))); setAmt({ ...amt, [id]: "" }); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  const plan = async (id: number, season: number, pct: number) => { try { setMsg(await sim.debtPlan(club, id, season, pct)); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  const hist = d.debts.flatMap((x: any) => x.history.map((h: any) => ({ ...h, creditor: x.creditor }))).sort((a: any, b: any) => (a.date < b.date ? 1 : -1));
  return (
    <>
      <Card wide title={"Dettes · " + d.club}>
        <div className="stat-row"><Stat l="Dette d'origine" v={eur(d.initial)} /><Stat l="Reste à rembourser" v={eur(d.remaining)} bad={d.remaining > d.balance} /><Stat l="Capital remboursé" v={eur(d.paid)} /><Stat l="Intérêts payés" v={eur(d.interest)} /><Stat l="Prochaine mensualité" v={eur(d.monthly)} /><Stat l="Prochaine échéance" v={d.next_due} /></div>
        <p className="muted">Les mensualités sont prélevées sur le compte du club chaque mois. Revenus mensuels estimés : {eur(d.monthly_revenue)}.</p>
        {msg && <p className="confirm">{msg}</p>}
        <Table rows={d.debts} empty="Aucune dette." cols={[{ head: "Créancier", cell: (x: any) => <><strong>{x.creditor}</strong><div className="snap-meta">{x.purpose}{x.from_file ? " · montant du fichier Excel" : " · estimation du jeu"}</div></> }, { head: "Origine", cell: (x: any) => eur(x.initial), className: "right" }, { head: "Reste", cell: (x: any) => <strong>{eur(x.remaining)}</strong>, className: "right" }, { head: "Taux", cell: (x: any) => `${x.rate.toLocaleString("fr-FR")} %` }, { head: "Mensualité", cell: (x: any) => `${eur(x.monthly)} + ${eur(x.next_interest)} d'intérêts`, className: "right" }, { head: "Fin", cell: (x: any) => x.remaining > 0 ? `${x.months_left} mois` : <span className="ok">soldée</span> }, { head: "Retards", cell: (x: any) => x.missed ? <span className="error">{x.missed}</span> : "0" },
          { head: "Remboursement anticipé", cell: (x: any) => d.can && x.remaining > 0 ? <span className="inline"><input style={{ width: 120 }} inputMode="numeric" placeholder="Montant (€)" value={amt[x.id] ?? ""} onChange={(e) => setAmt({ ...amt, [x.id]: e.target.value.replace(/\D/g, "") })} /><button className="btn" disabled={!Number(amt[x.id])} onClick={() => void repay(x.id)}>Rembourser</button></span> : null }]} />
        {d.can && d.debts.some((x: any) => x.remaining > 0) && <>
          <h3>Rembourser davantage certaines années</h3>
          <p className="muted">Choisissez, saison par saison, combien de fois la mensualité normale est remboursée. Si le solde du club ne suffit pas un mois donné, la mensualité normale est prélevée.</p>
          <Table rows={d.debts.filter((x: any) => x.remaining > 0)} cols={[{ head: "Créancier", cell: (x: any) => x.creditor }, ...[0, 1, 2, 3, 4].map((k) => ({ head: `${d.season + k}/${d.season + k + 1}`, cell: (x: any) => <select aria-label={`Remboursement ${d.season + k}`} value={x.plans.find((p: any) => p[0] === d.season + k)?.[1] ?? 100} onChange={(e) => void plan(x.id, d.season + k, Number(e.target.value))}>{[[100, "Normal"], [150, "× 1,5"], [200, "× 2"], [300, "× 3"], [500, "× 5"], [1000, "× 10"], [2000, "× 20"]].map(([v, l]) => <option key={v} value={v}>{l}</option>)}</select> }))]} />
        </>}
      </Card>
      <Card wide title="Historique des remboursements"><Table rows={hist.slice(0, 120)} empty="Aucun remboursement pour l'instant." cols={[{ head: "Date", cell: (h: any) => h.date }, { head: "Créancier", cell: (h: any) => h.creditor }, { head: "Capital", cell: (h: any) => eur(h.principal), className: "right" }, { head: "Intérêts", cell: (h: any) => eur(h.interest), className: "right" }, { head: "Type", cell: (h: any) => h.kind }]} /></Card>
    </>
  );
}

// ---------- Confrontations ----------
export function Ties({ rows, q }: { rows: any[]; q?: string }) {
  const { go } = useGame();
  const [all, setAll] = useState(false);
  const list = rows.filter((t) => !q || (t.a + " " + t.b).toLowerCase().includes(q.toLowerCase())).sort((a, b) => (b.mine ? 1 : 0) - (a.mine ? 1 : 0));
  return <>
    <Table rows={all ? list : list.slice(0, 32)} empty="Aucun match." cols={[
      { head: "Qualifié", cell: (t: any) => t.winner ? <span className="ok">{t.winner === t.a_uid ? t.a : t.b}</span> : <span className="muted">à jouer</span> },
      { head: "Confrontation", cell: (t: any) => <><span className={t.winner && t.winner !== t.a_uid ? "muted" : ""}>{t.mine ? <strong>{t.a}</strong> : t.a}</span> – <span className={t.winner && t.winner !== t.b_uid ? "muted" : ""}>{t.mine ? <strong>{t.b}</strong> : t.b}</span></> },
      { head: "Cumul", cell: (t: any) => t.agg ? <strong>{t.agg[0]}-{t.agg[1]}{t.pens ? ` (${t.pens[0]}-${t.pens[1]} tab)` : ""}</strong> : "—", className: "center" },
      { head: "Matchs", cell: (t: any) => t.legs.map((l: any) => l.score ? <button key={l.id} className="link" style={{ marginRight: 10 }} onClick={() => go("match", `${l.season}:${l.id}`)}>{l.date} : {l.home} {l.score}</button> : <span key={l.id} className="muted" style={{ marginRight: 10 }}>{l.date} ({l.home})</span>) },
    ]} />
    {list.length > 32 && !all && <button className="btn" onClick={() => setAll(true)}>Afficher les {list.length} confrontations</button>}
  </>;
}
export function Bracket({ rounds: raw }: { rounds: any[] }) {
  // Chaque tour est retiré au sort : les confrontations sont rangées pour que les deux clubs d'un match suivent leurs matchs d'origine.
  const rounds = raw.map((r) => ({ ...r }));
  for (let i = rounds.length - 2; i >= 0; i--) {
    const order: string[] = rounds[i + 1].ties.flatMap((t: any) => [t.a_uid, t.b_uid]);
    if (order.length) rounds[i].ties = rounds[i].ties.slice().sort((x: any, y: any) => (order.indexOf(x.winner) + 1 || 999) - (order.indexOf(y.winner) + 1 || 999));
  }
  return <div className="bracket">{rounds.map((r) => <div key={r.name} className="bk-col"><h3>{r.name}</h3>{r.ties.length ? r.ties.map((t: any, i: number) => <div key={i} className={"bk-tie" + (t.mine ? " mine" : "")}>{["a", "b"].map((s, j) => <div key={s} className={t.winner === t[s + "_uid"] ? "win" : t.winner ? "out" : ""}><span>{t[s]}</span><b>{t.agg ? t.agg[j] : ""}{t.pens ? ` (${t.pens[j]})` : ""}</b></div>)}</div>) : <div className="bk-tie muted">Tirage à venir</div>}</div>)}</div>;
}
const Scorers = ({ rows }: { rows: any[] }) => <Table rows={rows} empty="Aucun but pour l'instant." cols={[{ head: "Joueur", cell: (g: any) => <PlayerLink uid={g.uid}>{g.name}</PlayerLink> }, { head: "Club", cell: (g: any) => g.club ?? "—" }, { head: "Buts", cell: (g: any) => <strong>{g.goals}</strong>, className: "right" }]} />;

// ---------- Coupe et SuperCoupe de Miréva ----------
export function Cup() {
  const { status, tick } = useGame();
  const st = useLoad(() => (status?.started ? sim.cup() : Promise.resolve(null)), [status?.date, tick]);
  const [sel, setSel] = useState<number | null>(null);
  const [q, setQ] = useState("");
  if (!status?.started) return <NotStarted />;
  const d = st.data;
  if (!d) return <Card wide title="Coupe de Miréva"><p className="muted">{st.error ?? "Chargement…"}</p></Card>;
  const cur = sel ?? Math.max(1, d.round);
  const r = d.rounds[cur - 1];
  const done = r.ties.filter((t: any) => t.winner);
  const next = d.rounds.find((x: any) => x.status === "à venir");
  const sc = d.supercup;
  return (
    <>
      <Card wide title={`Coupe de Miréva ${sn(d.season)}`}>
        <div className="stat-row"><Stat l="Tour actuel" v={d.rounds[Math.max(1, d.round) - 1].name} /><Stat l="Clubs encore en lice" v={d.alive} /><Stat l="Prochain tirage" v={next ? next.draw ? `${next.name} : ${next.draw}` : `${next.name}, matchs dès le ${next.days[0]}` : "Tous effectués"} />{d.winner && <Stat l="Vainqueur" v={d.winner} />}</div>
        <div className="chips">{d.mine.map((m: any) => <span key={m[0]} className="chip">{m[1]} : {m[2] ? <span className="ok">{d.winner === m[1] ? "vainqueur" : "en lice"}</span> : <span className="error">éliminé</span>}</span>)}</div>
        <Tabs items={d.rounds.map((x: any) => [String(x.n), `${x.name}${x.status === "terminé" ? " ✓" : x.status === "en cours" ? " •" : ""}`])} value={String(cur)} onChange={(k) => setSel(Number(k))} />
        {r.status === "à venir" ? <p className="muted">Ce tour ({r.clubs} clubs) {r.draw ? `se débloque quand le précédent est terminé. Tirage le ${r.draw}, match(s)` : "ouvre la compétition. Match(s)"} le {r.days.join(" et le ")}.</p> : <>
          <p>{r.name} : {r.status}. {r.clubs} clubs, {done.length} qualifié(s) et {done.length} éliminé(s) sur {r.ties.length} confrontation(s). Dates : {r.days.join(" et ")}.</p>
          <input placeholder="Rechercher un club dans ce tour" value={q} onChange={(e) => setQ(e.target.value)} />
          <Ties key={cur} rows={r.ties} q={q} /></>}
      </Card>
      <Card wide title="Tableau final"><Bracket rounds={d.rounds.slice(4)} /></Card>
      <Card title="SuperCoupe de Miréva">
        {sc.result ? <p><strong>{sc.result[0]}</strong> remporte la SuperCoupe contre {sc.result[1]}, {sc.result[2]}.</p> : sc.tie ? <p>Affiche : <strong>{sc.tie[0].a} – {sc.tie[0].b}</strong>, le {sc.date}.</p> : <p>Match unique le {sc.date}, une fois toutes les compétitions de clubs terminées : champion de King's League contre vainqueur de la Coupe (ou finaliste en cas de doublé).</p>}
        {sc.tie && <Ties rows={sc.tie} />}
      </Card>
      <Card title="Buteurs de la Coupe"><Scorers rows={d.scorers} /></Card>
    </>
  );
}

// ---------- Compléments des coupes d'Europe ----------
export function EuroExtra({ x }: { x: any }) {
  const { go } = useGame();
  const mds = [...new Set<number>(x.matches.map((m: any) => m.md))];
  const lastPlayed = Math.max(0, ...x.matches.filter((m: any) => m.score).map((m: any) => m.md));
  const [md, setMd] = useState<number | null>(null);
  const cur = md ?? (lastPlayed || 1);
  return <>
    <h3>Calendrier de la phase de ligue</h3>
    <Tabs items={mds.map((m) => [String(m), `J${m}`])} value={String(cur)} onChange={(k) => setMd(Number(k))} />
    <Table rows={x.matches.filter((m: any) => m.md === cur)} onRow={(m: any) => m.score && go("match", `${m.season}:${m.id}`)} cols={[{ head: "Date", cell: (m: any) => m.date }, { head: "Domicile", cell: (m: any) => m.home, className: "right" }, { head: "Score", cell: (m: any) => m.score ?? "—", className: "center" }, { head: "Extérieur", cell: (m: any) => m.away }]} />
    {x.rounds.length > 0 && <><h3>Phase finale</h3><Bracket rounds={x.rounds} /></>}
    <h3>Buteurs</h3><Scorers rows={x.scorers} />
  </>;
}

// ---------- Sélections nationales ----------
export function Selections({ nation }: { nation: string | null }) {
  const { status, tick, go, refresh } = useGame();
  const [tab, setTab] = useState(nation ? "equipe" : "comps");
  const [uid, setUid] = useState<string | null>(nation);
  const [n, setN] = useState(0);
  const [msg, setMsg] = useState("");
  const [comp, setComp] = useState(0);
  const [pos, setPos] = useState("");
  useEffect(() => { if (nation) setUid(nation); }, [nation]);
  const st = useLoad(() => (status?.started ? sim.intl() : Promise.resolve(null)), [status?.date, tick]);
  const se = useLoad(() => (status?.started && uid ? sim.selection(uid) : Promise.resolve(null)), [status?.date, uid, n, tick]);
  if (!status?.started) return <NotStarted />;
  const d = st.data; const s = se.data; const c = d?.comps[comp];
  const act = async (f: () => Promise<any>) => { try { setMsg(String(await f())); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  const show = (u: string) => { setUid(u); setTab("equipe"); };
  const cols = (callup: boolean) => [
    { head: "Joueur", cell: (p: any) => <PlayerLink uid={p.uid}>{p.name}</PlayerLink> }, { head: "Poste", cell: (p: any) => p.pos }, { head: "Âge", cell: (p: any) => p.age }, { head: "GEN", cell: (p: any) => <Gen v={p.gen} /> }, { head: "Forme", cell: (p: any) => p.form }, { head: "Club", cell: (p: any) => p.club ?? "Libre" }, { head: "Capes", cell: (p: any) => p.caps }, { head: "Buts", cell: (p: any) => p.goals }, { head: "", cell: (p: any) => p.injured ? <span className="error">Blessé</span> : "" },
    ...(s?.can ? [{ head: "", cell: (p: any) => callup ? <button className="btn" disabled={s.locked || p.called} onClick={() => void act(() => sim.selectionCall(uid!, p.uid, true))}>{p.called ? "Convoqué" : "Convoquer"}</button> : <button className="btn" disabled={s.locked} onClick={() => void act(() => sim.selectionCall(uid!, p.uid, false))}>Retirer</button> }] : []),
  ];
  const mcols = [{ head: "Date", cell: (m: any) => m.date }, { head: "Compétition", cell: (m: any) => m.competition }, { head: "Domicile", cell: (m: any) => m.home, className: "right" }, { head: "Score", cell: (m: any) => m.score ?? "—", className: "center" }, { head: "Extérieur", cell: (m: any) => m.away }];
  const openMatch = (m: any) => m.score && go("match", `${m.season}:${m.id}`);
  return (
    <>
      <Card wide title="Sélections nationales"><Tabs items={[["equipe", s ? s.name : "Équipe"], ["comps", "Compétitions"], ["rank", "Classement mondial"], ["hist", "Palmarès"]]} value={tab} onChange={setTab} />{msg && <p className="confirm">{msg}</p>}
        {tab === "equipe" && !s && <p className="muted">Choisissez une sélection dans le classement mondial, ou devenez sélectionneur depuis « Mes fonctions ». <button className="link" onClick={() => go("fonctions")}>Mes fonctions</button></p>}
        {tab === "equipe" && s && <><div className="stat-row"><Stat l="Classement mondial" v={`${s.rank}e`} /><Stat l="Confédération" v={s.conf} /><Stat l="Points" v={s.points} /><Stat l="Convoqués" v={s.callups.length} /><Stat l="Sélectionneur" v={s.can ? "Vous" : s.coach} /></div>
          {s.can && <div className="form"><button className="btn primary" onClick={() => go("formation")}>Composition et tactique</button><button className="btn" disabled={s.locked} onClick={() => void act(() => sim.selectionAuto(uid!))}>Proposer une liste</button></div>}
          {s.locked && <p className="confirm">La liste est figée pendant le rassemblement ; la composition reste modifiable.</p>}</>}
        {tab === "comps" && (!d?.comps.length ? <p className="muted">Aucune compétition de sélections cette saison : elles commencent à la prochaine saison pour une partie déjà entamée.</p> : <div className="tabs">{d.comps.map((x: any, i: number) => <button key={x.key} className={"tab" + (i === comp ? " active" : "")} onClick={() => setComp(i)}>{x.name}{x.done ? " ✓" : ""}</button>)}</div>)}
        {tab === "rank" && <Table rows={d?.ranking ?? []} onRow={(r: any) => show(r.uid)} cols={[{ head: "#", cell: (r: any) => d.ranking.indexOf(r) + 1 }, { head: "Sélection", cell: (r: any) => r.mine ? <strong>{r.name}</strong> : r.name }, { head: "Confédération", cell: (r: any) => r.conf }, { head: "Points", cell: (r: any) => r.points, className: "right" }]} />}
        {tab === "hist" && <Table rows={d?.history ?? []} empty="Aucune compétition terminée." cols={[{ head: "Saison", cell: (r: any) => sn(r.season) }, { head: "Compétition", cell: (r: any) => r.comp }, { head: "Vainqueur", cell: (r: any) => <strong>{r.winner}</strong> }, { head: "Finaliste", cell: (r: any) => r.runner_up }, { head: "Score", cell: (r: any) => r.score }, { head: "Meilleur buteur", cell: (r: any) => r.scorer }]} />}
      </Card>
      {tab === "equipe" && s && <>
        <Card wide title={`Liste des convoqués (${s.callups.length})`}><Table rows={s.callups} empty="Aucun convoqué." cols={cols(false)} /></Card>
        <Card wide title="Calendrier et résultats"><Table rows={s.matches} empty="Aucun match prévu." onRow={openMatch} cols={mcols} /></Card>
        <Card wide title="Joueurs sélectionnables" actions={<select value={pos} onChange={(e) => setPos(e.target.value)}><option value="">Tous postes</option>{["G", "DD", "DC", "DG", "MDC", "MC", "MOC", "AD", "AG", "BU"].map((p) => <option key={p}>{p}</option>)}</select>}><Table rows={s.eligible.filter((p: any) => !pos || p.pos === pos)} cols={cols(true)} /></Card></>}
      {tab === "comps" && c && <>
        {c.winner && <Card wide title={c.name}><p>Vainqueur : <strong>{c.winner}</strong>{c.runner_up && <> contre {c.runner_up}</>}.</p></Card>}
        {c.rounds.length > 0 && <Card wide title="Phase finale"><Bracket rounds={c.rounds} />{c.rounds.map((r: any) => <details key={r.name}><summary>{r.name}</summary><Ties rows={r.ties} /></details>)}</Card>}
        {c.groups.map((g: any, i: number) => <Card key={i} title={`${g.league ? `Ligue ${g.league} · ` : ""}Groupe ${g.letter}`}><Table rows={g.rows} onRow={(r: any) => show(r.uid)} cols={[{ head: "#", cell: (r: any) => g.rows.indexOf(r) + 1 }, { head: "Sélection", cell: (r: any) => <>{r.mine ? <strong>{r.name}</strong> : r.name}{r.qualified && <span className="ok"> ✓</span>}</> }, { head: "J", cell: (r: any) => r.p }, { head: "G", cell: (r: any) => r.w }, { head: "N", cell: (r: any) => r.d }, { head: "P", cell: (r: any) => r.l }, { head: "Diff", cell: (r: any) => r.gf - r.ga }, { head: "Pts", cell: (r: any) => <strong>{r.pts}</strong> }]} /></Card>)}
        {c.qualified.length > 0 && <Card wide title="Équipes qualifiées"><p>{c.qualified.join(", ")}</p></Card>}
        <Card title="Buteurs"><Scorers rows={c.scorers} /></Card>
        <Card wide title="Matchs"><details><summary>{c.matches.length} matchs</summary><Table rows={c.matches} onRow={openMatch} cols={mcols} /></details></Card></>}
    </>
  );
}

// ---------- Terrain ----------
export function Pitch({ slots, layout, render, onClick, selected }: { slots: string[]; layout: any[]; render: (i: number) => ReactNode; onClick?: (i: number) => void; selected?: number | null }) {
  return <div className="pitchv"><svg viewBox="0 0 100 130" preserveAspectRatio="none" aria-hidden><rect x="2" y="2" width="96" height="126" /><line x1="2" y1="65" x2="98" y2="65" /><circle cx="50" cy="65" r="11" /><rect x="24" y="2" width="52" height="19" /><rect x="24" y="109" width="52" height="19" /></svg>
    {slots.map((s, i) => { const l = layout[i] ?? { x: 50, y: 50, role: "" }; return <button key={i} className={"pp" + (selected === i ? " sel" : "")} title={l.role} style={{ left: `${l.x}%`, top: `${94 - l.y * 0.92}%` }} onClick={() => onClick?.(i)}><small>{s}</small>{render(i)}</button>; })}</div>;
}
export function ClubEleven({ club }: { club: string }) {
  const { status, tick } = useGame();
  const st = useLoad(() => sim.lineupState(club), [club, status?.date, tick]);
  const d = st.data;
  if (!d) return null;
  const by = Object.fromEntries(d.squad.map((p: any) => [p.uid, p]));
  const lay = d.layout[d.current.formation];
  return <Card title={`Onze probable · ${d.current.formation}`}><p className="snap-meta">{lay?.style}{d.philosophy && ` · Philosophie : ${d.philosophy}`}</p><Pitch slots={d.current.xi.map((x: any) => x[1])} layout={lay?.slots ?? []} render={(i) => { const p = by[d.current.xi[i][0]]; return p ? <><PlayerLink uid={p.uid}>{p.name.split(" ").slice(-1)[0]}</PlayerLink><small>{p.gen}</small></> : "—"; }} /></Card>;
}

// ---------- Fenêtre joueur ----------
/** Carte de joueur du mode PLAYER. */
export const PlayerCard = ({ p }: { p: PlayerOut }) => (
  <span className={"pc " + (p.gen >= 85 ? "elite" : p.gen >= 75 ? "gold" : p.gen >= 65 ? "silver" : "bronze")}>
    <span className="pc-top"><span className="pc-gen"><b>{p.gen}</b><i>{p.pos}</i></span><Avatar name={p.name} uid={p.uid} /></span>
    <span className="pc-name">{p.name}</span>
    <span className="pc-club">{p.club ?? "Libre"} · {p.age} ans</span>
    <span className="pc-attrs">{ATTR_LABELS.map((l, i) => <span key={l} title={l}><i>{l.slice(0, 3)}</i><b>{p.attrs[i]}</b></span>)}</span>
    <span className="pc-foot"><span>{p.value}</span><span>{p.apps} MJ · {p.goals} B</span></span>
    {(p.injured || p.suspended > 0) && <span className="pc-alert">{p.injured ? "Blessé" : "Suspendu"}</span>}
  </span>
);
function Avatar({ name, uid }: { name: string; uid: string }) {
  let h = 7; for (const ch of uid + name) h = (h * 33 + ch.charCodeAt(0)) >>> 0;
  const skin = ["#f3cfb3", "#e2b08c", "#c68a5e", "#99623c", "#6d4327"][h % 5], hair = ["#1d1512", "#3b2417", "#6b4423", "#a9793f", "#2a2a2e"][(h >> 4) % 5], shirt = `hsl(${(h >> 8) % 360} 55% 42%)`, cut = (h >> 6) % 3;
  return <svg className="avatar" viewBox="0 0 100 100" role="img" aria-label={`Portrait illustré de ${name}`}><rect width="100" height="100" rx="16" fill="rgba(255,255,255,.07)" /><path d="M12 100c2-22 18-30 38-30s36 8 38 30z" fill={shirt} /><rect x="42" y="58" width="16" height="18" rx="6" fill={skin} /><ellipse cx="50" cy="42" rx="19" ry="23" fill={skin} /><path d={cut === 0 ? "M30 40c-2-20 10-26 20-26s23 6 20 26c-3-12-9-14-20-14s-17 2-20 14z" : cut === 1 ? "M29 44c-4-26 12-33 22-32 12 0 23 8 20 32-2-10-4-16-9-18-9 5-22 3-27 2-3 4-5 8-6 16z" : "M32 33c4-13 11-16 18-16s15 3 18 16c-8-6-28-6-36 0z"} fill={hair} /><circle cx="43" cy="43" r="2" fill="#222" /><circle cx="57" cy="43" r="2" fill="#222" /><path d="M44 54q6 4 12 0" stroke="#7a3f33" strokeWidth="2" fill="none" /></svg>;
}
function SeasonDetail({ l, onBack }: { l: any; onBack: () => void }) {
  return <>
    <div className="row-between"><h3>Saison {sn(l.season)}{l.current ? " (en cours)" : " · lecture seule"}</h3><button className="btn" onClick={onBack}>‹ Toutes les saisons</button></div>
    <div className="stat-row"><Stat l="Club" v={l.club} /><Stat l="Compétition" v={l.division || "—"} /><Stat l="Poste" v={l.pos} /><Stat l="Âge" v={l.age} /><Stat l="GEN" v={`${l.gen_start} à ${l.gen_end}`} /><Stat l="Potentiel" v={l.potential} /><Stat l="Valeur début" v={eur(l.value_start)} /><Stat l="Valeur fin" v={eur(l.value_end)} /><Stat l="Salaire hebdo" v={eur(l.wage)} /></div>
    <div className="stat-row"><Stat l="Matchs" v={l.apps} /><Stat l="Buts" v={l.goals} /><Stat l="Passes déc." v={l.assists} /><Stat l="Sans encaisser" v={l.clean_sheets} /><Stat l="Jaunes" v={l.yellows} /><Stat l="Rouges" v={l.reds} /><Stat l="Note moyenne" v={l.rating ? l.rating.toFixed(1) : "—"} /><Stat l="Sélections" v={l.caps} /><Stat l="Buts en sélection" v={l.intl_goals} /></div>
    <h3>Clubs de la saison</h3><Table rows={l.spells} empty="Sans club." cols={[{ head: "Club", cell: (s: any) => s.club }, { head: "Matchs", cell: (s: any) => s.apps }, { head: "Buts", cell: (s: any) => s.goals }, { head: "Passes déc.", cell: (s: any) => s.assists }]} />
    <h3>Titres et récompenses</h3>{[...l.titles, ...(l.awards ?? [])].length ? <div className="chips">{[...l.titles, ...(l.awards ?? [])].map((t: string) => <span key={t} className="chip">🏆 {t}</span>)}</div> : <p className="muted">Aucun cette saison.</p>}
    <h3>Attributs en fin de saison</h3><Attrs v={l.attrs} />
  </>;
}
const Attrs = ({ v }: { v: number[] }) => <div className="attrs-wrap">{useMode() === "player" && <Radar labels={ATTR_LABELS} v={v} />}<div className="attrs">{ATTR_LABELS.map((l, i) => <div key={l} className="attr"><span>{l}</span><div className="bar"><div style={{ width: `${v[i]}%` }} /></div><span className="mono">{v[i]}</span></div>)}</div></div>;

export function PlayerWindow({ uid, onClose, manage }: { uid: string; onClose: () => void; manage: (p: any, reload: () => void) => ReactNode }) {
  const { status, go } = useGame();
  const [tab, setTab] = useState("profil");
  const [season, setSeason] = useState<any>(null);
  const st = useLoad(() => sim.profile(uid), [uid, status?.date]);
  useEffect(() => { setTab("profil"); setSeason(null); }, [uid]);
  useEffect(() => { const k = (e: KeyboardEvent) => { if (e.key === "Escape") onClose(); }; window.addEventListener("keydown", k); return () => window.removeEventListener("keydown", k); }, [onClose]);
  const d = st.data; const p = d?.player;
  return (
    <div role="dialog" aria-modal="true" aria-label="Fiche joueur" className="modal" onClick={onClose}><div className="card wide player-win" onClick={(e) => e.stopPropagation()}>
      {!d ? <div className="row-between"><p className={st.error ? "error" : "muted"}>{st.error ?? "Chargement…"}</p><button className="btn" onClick={onClose}>Fermer</button></div> : <>
        <div className="hero"><Avatar name={p.name} uid={p.uid} /><div><h1>{p.name}</h1><div className="sub">{p.age} ans · {p.nationality || "nationalité inconnue"} · {p.club ?? (p.retired ? "retraité" : "libre")}{d.team ? ` (U${d.team})` : ""}</div>
          <div className="chips"><span className="chip"><strong>{p.pos}</strong>{d.alt.length ? ` · aussi ${d.alt.join(", ")}` : ""}</span><span className="chip">GEN <strong>{p.gen}</strong></span><span className="chip">Potentiel {p.potential}</span><span className="chip">{d.profile}</span>{p.injured && <span className="chip error">Blessé jusqu'au {d.injured_until}</span>}{p.suspended > 0 && <span className="chip error">Suspendu</span>}{p.generated && <span className="chip">Généré</span>}{p.edited && <span className="chip">Édité EFL</span>}</div></div>
          <div className="form">{p.club_uid && <button className="btn" onClick={() => { onClose(); go("clubs", p.club_uid); }}>Voir le club</button>}<button className="btn" onClick={onClose}>Fermer</button></div></div>
        <Tabs items={[["profil", "Profil"], ["stats", "Saison en cours"], ["carriere", "Carrière"], ["transferts", "Transferts"], ["palmares", "Palmarès"], ["gestion", "Gestion"]]} value={tab} onChange={(k) => { setTab(k); setSeason(null); }} />
        <div className="player-body">
          {tab === "profil" && <><div className="stat-row"><Stat l="Valeur" v={eur(d.value_cents)} /><Stat l="Salaire" v={`${eur(d.wage_cents)} / sem.`} /><Stat l="Contrat" v={p.club ? `juin ${p.contract_end}` : "—"} /><Stat l="Situation" v={d.status} /><Stat l="Forme" v={p.form} /><Stat l="Moral" v={p.morale} /><Stat l="Fatigue" v={p.fatigue} /></div>
            <Attrs v={p.attrs} /><dl className="facts"><dt>Date de naissance</dt><dd>{d.birth}</dd><dt>Style de jeu</dt><dd>{d.profile}</dd><dt>Sélection</dt><dd>{d.nation ? `convoqué : ${d.nation}` : "non convoqué"} · {d.caps[0]} cape(s), {d.caps[1]} but(s)</dd><dt>Clubs intéressés</dt><dd>{d.interest.join(", ") || "aucun"}</dd></dl></>}
          {tab === "stats" && <div className="stat-row"><Stat l="Matchs" v={p.apps} /><Stat l="Buts" v={p.goals} /><Stat l="Passes déc." v={p.assists} /><Stat l="Sans encaisser" v={d.stats.clean} /><Stat l="Jaunes" v={d.stats.yellows} /><Stat l="Rouges" v={d.stats.reds} /><Stat l="Note moyenne" v={p.rating ? p.rating.toFixed(1) : "—"} /><Stat l="Capes (saison)" v={d.caps_season[0]} /><Stat l="Carrière" v={`${p.career_goals} buts en ${p.career_apps} matchs`} /></div>}
          {tab === "carriere" && (season ? <SeasonDetail l={season} onBack={() => setSeason(null)} /> : <><p className="muted">Cliquez une saison pour la revoir en entier. Les saisons jouées avant la V0.10 n'ont pas été enregistrées.</p>
            <Table rows={d.seasons} empty="Aucune saison enregistrée." onRow={setSeason} cols={[{ head: "Saison", cell: (l: any) => <strong>{sn(l.season)}{l.current ? " •" : ""}</strong> }, { head: "Club(s)", cell: (l: any) => [...new Set(l.spells.map((s: any) => s.club))].join(", ") || l.club }, { head: "Poste", cell: (l: any) => l.pos }, { head: "GEN", cell: (l: any) => <>{l.gen_start === l.gen_end ? l.gen_end : `${l.gen_start} à ${l.gen_end}`}</> }, { head: "Valeur", cell: (l: any) => eur(l.value_end), className: "right" }, { head: "MJ", cell: (l: any) => l.apps }, { head: "Buts", cell: (l: any) => l.goals }, { head: "PD", cell: (l: any) => l.assists }, { head: "Note", cell: (l: any) => l.rating ? l.rating.toFixed(1) : "—" }, { head: "Capes", cell: (l: any) => l.caps }, { head: "Titres", cell: (l: any) => l.titles.length + (l.awards?.length ?? 0) || "" }]} />
            <h3>Changements de poste</h3>{d.pos_changes.length ? <ul>{d.pos_changes.map((c: any, i: number) => <li key={i}>{sn(c[0])} : {c[1]} devient {c[2]}</li>)}</ul> : <p className="muted">Aucun.</p>}</>)}
          {tab === "transferts" && <Table rows={d.transfers} empty="Aucun transfert enregistré." cols={[{ head: "Date", cell: (t: any) => t.date }, { head: "De", cell: (t: any) => t.from }, { head: "Vers", cell: (t: any) => t.to }, { head: "Type", cell: (t: any) => t.kind }, { head: "Montant", cell: (t: any) => eur(t.fee), className: "right" }]} />}
          {tab === "palmares" && <><h3>Titres collectifs</h3>{d.titles.length ? <ul>{d.titles.slice().reverse().map((t: any, i: number) => <li key={i}>{sn(t[0])} : {t[1]}</li>)}</ul> : <p className="muted">Aucun titre.</p>}<h3>Récompenses individuelles</h3>{d.awards.length ? <ul>{d.awards.map((t: any, i: number) => <li key={i}>{sn(t[0])} : {t[1]} ({t[2]})</li>)}</ul> : <p className="muted">Aucune récompense.</p>}</>}
          {tab === "gestion" && manage(d, st.reload)}
        </div></>}
    </div></div>
  );
}

// ---------- Entraîneur (V0.12) ----------
export function CoachPanel({ club, onChange }: { club: string; onChange?: () => void }) {
  const { status, refresh } = useGame();
  const [n, setN] = useState(0);
  const [msg, setMsg] = useState("");
  const [open, setOpen] = useState(false);
  const st = useLoad(() => sim.coachState(club), [club, status?.date, n]);
  const d = st.data;
  if (!d) return null;
  const act = async (f: () => Promise<string>) => { try { setMsg(await f()); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); onChange?.(); };
  return (
    <Card wide title="Entraîneur">
      <div className="stat-row"><Stat l="En poste" v={d.name} /><Stat l="Qualité" v={d.quality} /><Stat l="Dispositif" v={d.formation} /><Stat l="Indemnité de départ" v={eur(d.severance)} /></div>
      {msg && <p className="confirm">{msg}</p>}
      {d.can && <div className="form"><button className="btn primary" onClick={() => setOpen(!open)}>{open ? "Fermer la liste" : "Recruter un entraîneur"}</button>{!d.interim && <button className="btn" onClick={() => { if (confirm(`Licencier ${d.name} ? Indemnité : ${eur(d.severance)}.`)) void act(() => sim.coachFire(club)); }}>Licencier</button>}</div>}
      {d.can && open && <><p className="muted">Recruter remplace l'entraîneur en poste : son indemnité s'ajoute à la prime de signature. La liste change chaque mois.</p>
        <Table rows={d.market} cols={[{ head: "Entraîneur", cell: (x: any) => <strong>{x.name}</strong> }, { head: "Qualité", cell: (x: any) => x.quality }, { head: "Dispositif", cell: (x: any) => x.formation }, { head: "Prime", cell: (x: any) => eur(x.cost), className: "right" }, { head: "", cell: (x: any) => <button className="btn" onClick={() => void act(() => sim.coachHire(club, x.name))}>Recruter</button> }]} /></>}
    </Card>
  );
}

// ---------- Ballon d'Or mondial (V0.12) ----------
export function BallonPanel({ years }: { years: any[] }) {
  const [k, setK] = useState(0);
  const list = years.slice().reverse();
  const y = list[k];
  return (
    <Card wide title="Ballon d'Or mondial" actions={list.length > 1 ? <select aria-label="Saison du Ballon d'Or" value={k} onChange={(e) => setK(Number(e.target.value))}>{list.map((x, i) => <option key={x.season} value={i}>{x.season}/{x.season + 1}</option>)}</select> : undefined}>
      {!y ? <p className="muted">Le top 10 mondial est établi à la fin de chaque saison, tous clubs confondus.</p> : <Table rows={y.top.map((r: any, i: number) => ({ ...r, i }))} cols={[
        { head: "#", cell: (r: any) => r.i === 0 ? "🏆 1" : r.i + 1 }, { head: "Joueur", cell: (r: any) => <PlayerLink uid={r.player_uid}>{r.name}</PlayerLink> }, { head: "Club", cell: (r: any) => r.club }, { head: "Poste", cell: (r: any) => r.pos }, { head: "GEN", cell: (r: any) => r.gen }, { head: "Statistiques", cell: (r: any) => r.stats }, { head: "Titres", cell: (r: any) => r.reason },
      ]} />}
    </Card>
  );
}
