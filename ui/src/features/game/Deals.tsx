import { useEffect, useState } from "react";
import { sim } from "../../ipc/sim";
import { Card, Table, useLoad } from "../../components/ui";
import { useGame } from "./nav";
import { NotStarted } from "./Pages";
import { PlayerLink } from "./V10";

const eur = (cents: number) => (cents / 100).toLocaleString("fr-FR", { maximumFractionDigits: 0 }) + " €";
const CLUB_ROLES = ["president", "sporting_director"];

// ---------- Transferts : marché, négociations, ventes ----------
export function TransferMarket({ club }: { club: string | null }) {
  const { status, role, openDeal, go, tick } = useGame();
  const [tab, setTab] = useState<"marche" | "neg" | "vente" | "histo">("marche");
  const [f, setF] = useState<any>({ query: "", pos: "", status: "tous", sort: "gen", age_min: 0, age_max: 0, gen_min: 0, gen_max: 0, pot_min: 0, value_max_eur: 0, level: 0 });
  const [msg, setMsg] = useState("");
  const [n, setN] = useState(0);
  const canAct = CLUB_ROLES.includes(role) && !!club;
  const market = useLoad(() => (status?.started && club && tab === "marche" ? sim.marketSearch(club, f) : Promise.resolve(null)), [status?.date, club, tab, JSON.stringify(f), n]);
  const deals = useLoad(() => (status?.started && club && tab === "neg" ? sim.dealsList(club) : Promise.resolve(null)), [status?.date, club, tab, tick, n]);
  const squad = useLoad(() => (status?.started && club && tab === "vente" ? sim.squadMarket(club) : Promise.resolve(null)), [status?.date, club, tab, n, tick]);
  const hist = useLoad(() => (status?.started && tab === "histo" ? sim.transfers(200) : Promise.resolve([])), [status?.date, tab]);
  const [asks, setAsks] = useState<Record<string, number>>({});
  if (!status?.started) return <NotStarted />;
  const act = async (fn: () => Promise<any>, then?: (r: any) => void) => { try { const r = await fn(); if (then) then(r); else setMsg(String(r ?? "")); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); };
  const set = (k: string, v: any) => setF({ ...f, [k]: v });
  const num = (k: string, label: string) => <label className="field"><span>{label}</span><input type="number" value={f[k] || ""} onChange={(e) => set(k, Number(e.target.value) || 0)} style={{ width: 90 }} /></label>;
  const tabs: [string, string][] = [["marche", "Marché"], ["neg", "Négociations"], ["vente", "Mes joueurs"], ["histo", "Historique"]];
  return (
    <>
      <Card wide title="Transferts" actions={<div className="form">{tabs.map(([k, l]) => <button key={k} className={"btn" + (tab === k ? " primary" : "")} onClick={() => setTab(k as any)}>{l}</button>)}</div>}>
        {!canAct && <p className="muted">Les offres sont réservées aux rôles Président et Directeur sportif (club actif requis). Vous pouvez consulter le marché.</p>}
        {msg && <p className="confirm">{msg}</p>}
        {tab === "marche" && <>
          <div className="form" style={{ flexWrap: "wrap" }}>
            <label className="field"><span>Nom</span><input value={f.query} onChange={(e) => set("query", e.target.value)} /></label>
            <label className="field"><span>Poste</span><select value={f.pos} onChange={(e) => set("pos", e.target.value)}><option value="">Tous</option>{["G", "DD", "DC", "DG", "MDC", "MC", "MOC", "AD", "AG", "BU"].map((p) => <option key={p}>{p}</option>)}</select></label>
            {num("age_min", "Âge min")}{num("age_max", "Âge max")}{num("gen_min", "GEN min")}{num("gen_max", "GEN max")}{num("pot_min", "POT min")}{num("value_max_eur", "Valeur max (€)")}{num("level", "Division (1-9)")}
            <label className="field"><span>Disponibilité</span><select value={f.status} onChange={(e) => set("status", e.target.value)}>{["tous", "transférable", "prêtable", "libre", "sous contrat"].map((p) => <option key={p}>{p}</option>)}</select></label>
            <label className="field"><span>Tri</span><select value={f.sort} onChange={(e) => set("sort", e.target.value)}><option value="gen">GEN</option><option value="valeur">Valeur</option><option value="potentiel">Potentiel</option><option value="age">Âge</option></select></label>
          </div>
          <p className="muted">{market.data ? `${market.data.total} joueur(s) — ${Math.min(market.data.total, market.data.rows.length)} affiché(s).` : "Chargement…"}</p>
          <Table rows={market.data?.rows ?? []} cols={[
            { head: "Joueur", cell: (r: any) => <PlayerLink uid={r.uid}>{r.name}</PlayerLink> }, { head: "Âge", cell: (r: any) => r.age }, { head: "Poste", cell: (r: any) => r.pos },
            { head: "GEN", cell: (r: any) => r.gen }, { head: "POT", cell: (r: any) => r.potential },
            { head: "Club", cell: (r: any) => r.club ?? "Libre" }, { head: "Div.", cell: (r: any) => r.division ?? "—" },
            { head: "Valeur", cell: (r: any) => eur(r.value), className: "right" }, { head: "Prix demandé", cell: (r: any) => r.club ? eur(r.ask) : "—", className: "right" },
            { head: "Contrat", cell: (r: any) => r.contract_end }, { head: "Statut", cell: (r: any) => r.status },
            { head: "Intérêt", cell: (r: any) => <span className="cut" title={r.interest.join(", ")}>{r.interest.join(", ") || "—"}</span> },
            { head: "", cell: (r: any) => canAct ? <span className="form">
              <button className="btn primary" onClick={() => void act(() => sim.dealOpen(role, club!, r.uid), (id) => openDeal(id))}>Négocier</button>
              {r.status === "prêtable" && <button className="btn" onClick={() => void act(() => sim.loanIn(role, club!, r.uid))}>Emprunter</button>}
            </span> : null },
          ]} />
        </>}
        {tab === "neg" && <>
          <Table rows={deals.data?.deals ?? []} empty="Aucune négociation." onRow={(d: any) => openDeal(d.id)} cols={[
            { head: "Date", cell: (d: any) => d.date }, { head: "Type", cell: (d: any) => d.selling ? "Vente" : "Achat" }, { head: "Joueur", cell: (d: any) => d.player }, { head: "Club", cell: (d: any) => d.other ?? "Libre" },
            { head: "Indemnité", cell: (d: any) => eur(d.fee), className: "right" },
            { head: "État", cell: (d: any) => ["Entre clubs", "Contrat du joueur", "Conclu", "Terminée sans accord"][d.stage] },
          ]} />
          <p className="muted">Les offres reçues apparaissent aussi dans la boîte mail. Cliquez une ligne pour ouvrir la négociation.</p>
        </>}
        {tab === "vente" && <>
          <p className="muted">Placez un joueur sur la liste des transferts avec un prix, ou sur la liste des prêts : les clubs s'y intéressent davantage et leurs demandes arrivent dans les messages.</p>
          <Table rows={squad.data ?? []} cols={[
            { head: "Joueur", cell: (r: any) => <PlayerLink uid={r.uid}>{r.name}</PlayerLink> }, { head: "Âge", cell: (r: any) => r.age }, { head: "Poste", cell: (r: any) => r.pos }, { head: "GEN", cell: (r: any) => r.gen },
            { head: "Valeur", cell: (r: any) => eur(r.value), className: "right" }, { head: "Salaire/sem.", cell: (r: any) => eur(r.wage), className: "right" }, { head: "Contrat", cell: (r: any) => r.contract_end },
            { head: "Liste", cell: (r: any) => r.listed || r.loan ? <>{r.listed && <strong>Vente {eur(r.listed)}</strong>}{r.listed && r.loan ? " · " : ""}{r.loan && <strong>Prêt</strong>}</> : "—" },
            { head: "", cell: (r: any) => canAct ? <span className="form">
              <input type="number" style={{ width: 110 }} placeholder="Prix (€)" value={asks[r.uid] ?? Math.round(r.value / 100)} onChange={(e) => setAsks({ ...asks, [r.uid]: Number(e.target.value) })} />
              <button className="btn" onClick={() => void act(() => sim.listPlayer(role, r.uid, asks[r.uid] ?? Math.round(r.value / 100), true))}>Mettre en vente</button>
              <button className="btn" onClick={() => void act(() => sim.listLoan(r.uid, !r.loan))}>{r.loan ? "Retirer du prêt" : "Proposer en prêt"}</button>
              {r.listed && <button className="btn" onClick={() => void act(() => sim.listPlayer(role, r.uid, 0, false))}>Retirer</button>}
            </span> : null },
          ]} />
        </>}
        {tab === "histo" && <Table rows={hist.data ?? []} empty="Aucun transfert pour l'instant." cols={[
          { head: "Date", cell: (r: any) => r[0].date }, { head: "Joueur", cell: (r: any) => <PlayerLink uid={r[0].player_uid}>{r[0].player}</PlayerLink> }, { head: "De", cell: (r: any) => r[1] }, { head: "Vers", cell: (r: any) => r[2] }, { head: "Type", cell: (r: any) => r[0].kind }, { head: "Montant", cell: (r: any) => r[3], className: "right" },
        ]} />}
      </Card>
      {!club && <Card wide title="Club requis"><p>Activez une fonction de Président ou de Directeur sportif dans la barre du haut.</p><button className="btn" onClick={() => go("accueil")}>Accueil</button></Card>}
    </>
  );
}

// ---------- Fenêtre de négociation ----------
export function DealModal({ id, onClose }: { id: number; onClose: () => void }) {
  const { role, refresh } = useGame();
  const [n, setN] = useState(0);
  const st = useLoad(() => sim.dealState(id), [id, n]);
  const d = st.data;
  const [f, setF] = useState<any>({});
  const [msg, setMsg] = useState("");
  useEffect(() => {
    if (!d) return;
    setF((p: any) => ({
      fee: p.fee ?? Math.ceil((d.ask ?? d.fee) / 100), bonus: p.bonus ?? 0, sell_on: p.sell_on ?? 0, swap: p.swap ?? "",
      wage: p.wage ?? Math.ceil(d.suggested_wage / 100), years: p.years ?? 3, signing: p.signing ?? 0, perf: p.perf ?? 0, counter: p.counter ?? Math.round(d.fee / 100) + 1,
    }));
  }, [d?.id, d?.stage, d?.ask, d?.fee]);
  const [mine, setMine] = useState<any[]>([]);
  useEffect(() => { if (d && !d.selling) void sim.squadMarket(d.me_uid).then(setMine).catch(() => {}); }, [d?.me_uid, d?.selling]);
  if (!d) return null;
  const can = CLUB_ROLES.includes(role);
  const run = async (fn: () => Promise<any>) => { try { setMsg(String(await fn())); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  const p = d.player;
  const num = (k: string, label: string, w = 120) => <label className="field"><span>{label}</span><input type="number" style={{ width: w }} value={f[k] ?? ""} onChange={(e) => setF({ ...f, [k]: Number(e.target.value) })} /></label>;
  const stageName = ["Négociation entre clubs", "Négociation avec le joueur", "Transfert conclu", "Terminée sans accord"][d.stage];
  const over = d.stage >= 2;
  return (
    <div role="dialog" aria-modal="true" style={{ position: "fixed", inset: 0, background: "rgba(0,0,0,.65)", zIndex: 50, display: "grid", placeItems: "center", padding: 16 }} onClick={onClose}>
      <div className="card wide" style={{ maxWidth: 980, width: "100%", maxHeight: "92vh", overflow: "auto", background: "var(--surface-solid)" }} onClick={(e) => e.stopPropagation()}>
        <div className="row-between"><h2>{d.selling ? "Offre reçue" : "Recrutement"} — {p.name}</h2><button className="btn" onClick={onClose}>Fermer</button></div>
        <p className="muted">{stageName} · tour {d.rounds}</p>
        <div className="stat-row" style={{ marginBottom: 16 }}>
          <div className="stat"><small>Joueur</small><b><PlayerLink uid={p.uid}>{p.name}</PlayerLink></b><small>{p.pos} · {p.age} ans · GEN {p.gen} / POT {p.potential}</small></div>
          <div className="stat"><small>Club actuel</small><b>{p.club ?? "Libre"}</b><small>contrat jusqu'en {p.contract_end}</small></div>
          <div className="stat"><small>Valeur marchande</small><b>{eur(p.value)}</b><small>salaire actuel {eur(p.wage)}/sem.</small></div>
          <div className="stat"><small>{d.selling ? "Club acheteur" : "Votre club"}</small><b>{d.selling ? d.other : d.me}</b><small>solde {eur(d.balance)}</small></div>
        </div>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 16 }}>
          <div>
            <h3>1. Entre les clubs — indemnité</h3>
            {d.selling ? <>
              <p>{d.other} propose <strong>{eur(d.fee)}</strong>.</p>
              {!over && can && <div className="form">
                <button className="btn primary" onClick={() => void run(() => sim.dealSell(role, id, "accept", 0))}>Accepter</button>
                <button className="btn" onClick={() => void run(() => sim.dealSell(role, id, "refuse", 0))}>Refuser</button>
                {num("counter", "Contre-proposition (€)")}
                <button className="btn" onClick={() => void run(() => sim.dealSell(role, id, "counter", f.counter))}>Négocier davantage</button>
              </div>}
            </> : <>
              <p>{d.other ? <>Prix demandé par <strong>{d.other}</strong> : <strong>{eur(d.ask)}</strong>.</> : "Joueur libre : aucune indemnité."}</p>
              {d.stage === 0 && can && <>
                <div className="form" style={{ flexWrap: "wrap" }}>
                  {num("fee", "Indemnité (€)")}{num("bonus", "Bonus (€)")}{num("sell_on", "Revente (%)", 70)}
                  <label className="field"><span>Échange avec</span><select value={f.swap} onChange={(e) => setF({ ...f, swap: e.target.value })}><option value="">Aucun</option>{mine.map((m) => <option key={m.uid} value={m.uid}>{m.name} ({m.pos}, GEN {m.gen})</option>)}</select></label>
                </div>
                <div className="form"><button className="btn primary" onClick={() => void run(() => sim.dealOffer(role, id, f.fee, f.bonus, f.sell_on, f.swap || null))}>Envoyer l'offre</button><button className="btn" onClick={() => void run(async () => { await sim.dealCancel(role, id); return "Négociation abandonnée."; })}>Abandonner</button></div>
              </>}
              {d.stage >= 1 && d.other && <p className="ok">Accord : {eur(d.fee)}{d.bonus ? ` + ${eur(d.bonus)} de bonus` : ""}{d.sell_on ? ` + ${d.sell_on} % à la revente` : ""}{d.swap ? ` + échange avec ${d.swap}` : ""}.</p>}
            </>}
          </div>
          <div>
            <h3>2. Avec le joueur — contrat</h3>
            {d.selling ? <p className="muted">Le joueur accepte de rejoindre l'acheteur si les clubs s'accordent.</p> : d.stage === 1 && can ? <>
              <p className="muted">Salaire de référence estimé : {eur(d.suggested_wage)} par semaine pour 3 ans.</p>
              <div className="form" style={{ flexWrap: "wrap" }}>{num("wage", "Salaire/sem. (€)")}{num("years", "Durée (ans)", 70)}{num("signing", "Prime de signature (€)")}{num("perf", "Primes de perf./an (€)")}</div>
              <div className="form"><button className="btn primary" onClick={() => void run(() => sim.dealContract(role, id, f.wage, f.years, f.signing, f.perf))}>Proposer le contrat</button><button className="btn" onClick={() => void run(async () => { await sim.dealCancel(role, id); return "Négociation abandonnée."; })}>Abandonner</button></div>
            </> : <p className="muted">{d.stage === 0 ? "Disponible une fois l'accord entre clubs obtenu." : d.stage === 2 ? `Signé : ${eur(d.wage)}/sem. jusqu'en ${p.contract_end}.` : "—"}</p>}
          </div>
        </div>
        {msg && <p className="confirm">{msg}</p>}
        <h3>Historique des échanges</h3>
        <ul style={{ listStyle: "none", padding: 0, display: "grid", gap: 6 }}>
          {d.history.slice().reverse().map((h: any, i: number) => <li key={i}><span className="muted">{h.date}</span> <strong>{h.who}</strong> — {h.text}</li>)}
        </ul>
      </div>
    </div>
  );
}

// ---------- Boîte mail ----------
export function Mailbox({ club }: { club: string | null }) {
  const { status, role, go, openDeal, refresh, tick } = useGame();
  const [n, setN] = useState(0);
  const [cat, setCat] = useState("Toutes");
  const [sel, setSel] = useState<number | null>(null);
  const [only, setOnly] = useState<"tous" | "non-lus" | "importants">("tous");
  const [msg, setMsg] = useState("");
  const st = useLoad(() => (status?.started ? sim.mailList(role, club) : Promise.resolve(null)), [status?.date, role, club, n, tick]);
  if (!status?.started) return <NotStarted />;
  const all: any[] = st.data?.mails ?? [];
  const cats = ["Toutes", ...Array.from(new Set(all.map((m) => m.category)))];
  const list = all.filter((m) => (cat === "Toutes" || m.category === cat) && (only === "tous" || (only === "non-lus" ? !m.read : m.starred)));
  const cur = all.find((m) => m.id === sel);
  const open = async (m: any) => { setSel(m.id); setMsg(""); if (!m.read) { await sim.mailRead(m.id); setN((x) => x + 1); await refresh(); } };
  const doAct = async (m: any, a: any) => {
    try {
      const r = await sim.mailAction(role, m.id, a.kind, a.arg);
      if (r.startsWith("page:")) { const [pg, arg] = r.slice(5).split("#"); go(pg, arg); }
      else if (r.startsWith("deal:")) openDeal(Number(r.slice(5)));
      else setMsg(r);
    } catch (e) { setMsg(String(e)); }
    setN((x) => x + 1); await refresh();
  };
  return (
    <Card wide title={`Messages${st.data?.unread ? ` — ${st.data.unread} non lu(s)` : ""}`}>
      <div className="form">{cats.map((c) => <button key={c} className={"btn" + (cat === c ? " primary" : "")} onClick={() => setCat(c)}>{c}</button>)}
        <select value={only} onChange={(e) => setOnly(e.target.value as any)}><option value="tous">Tous</option><option value="non-lus">Non lus</option><option value="importants">Importants ★</option></select></div>
      <div style={{ display: "grid", gridTemplateColumns: "minmax(280px, 1fr) 2fr", gap: 16, marginTop: 12 }}>
        <div style={{ maxHeight: 560, overflow: "auto", display: "grid", gap: 4, alignContent: "start" }}>
          {list.length === 0 && <p className="muted">Aucun message pour ce rôle.</p>}
          {list.map((m) => (
            <button key={m.id} className="btn" onClick={() => void open(m)} style={{ textAlign: "left", display: "block", borderLeft: m.read ? "3px solid transparent" : "3px solid var(--accent, #3ddc97)", background: sel === m.id ? "rgba(255,255,255,.08)" : undefined }}>
              <div style={{ fontWeight: m.read ? 400 : 700 }}>{m.starred ? "★ " : ""}{m.subject}</div>
              <div className="muted" style={{ fontSize: 12 }}>{m.date} · {m.category}{m.acts.length && !m.done ? " · action requise" : ""}</div>
            </button>
          ))}
        </div>
        <div>
          {!cur ? <p className="muted">Sélectionnez un message.</p> : <>
            <div className="row-between"><h3>{cur.subject}</h3><button className="btn" onClick={() => void sim.mailStar(cur.id).then(() => setN((x) => x + 1))}>{cur.starred ? "★ Important" : "☆ Marquer important"}</button></div>
            <p className="muted">{cur.date} · {cur.category}{cur.club ? " · " + cur.club : ""}</p>
            <p>{cur.body}</p>
            <div className="form">{cur.acts.map((a: any, i: number) => <button key={i} className={"btn" + (i === 0 ? " primary" : "")} disabled={cur.done && !["page", "deal_open"].includes(a.kind)} onClick={() => void doAct(cur, a)}>{a.label}</button>)}</div>
            {cur.done && cur.acts.length > 0 && <p className="muted">Réponse déjà donnée.</p>}
            {msg && <p className="confirm">{msg}</p>}
          </>}
        </div>
      </div>
    </Card>
  );
}

// ---------- Récompenses (Directeur MFA) ----------
export function AwardsPanel() {
  const { status, role, refresh } = useGame();
  const [n, setN] = useState(0);
  const [msg, setMsg] = useState("");
  const st = useLoad(() => (status?.started ? sim.awardsState() : Promise.resolve(null)), [status?.date, n]);
  const [open, setOpen] = useState<string | null>(null);
  const cer = st.data?.ceremony;
  const choose = async (key: string, i: number) => { try { setMsg(await sim.awardChoose(role, key, i)); } catch (e) { setMsg(String(e)); } setN((x) => x + 1); await refresh(); };
  return (
    <>
      <Card wide title={cer ? `Cérémonie des récompenses ${cer.season}` : "Récompenses"}>
        {!cer ? <p className="muted">Aucune cérémonie en attente : elle est préparée automatiquement à la fin de chaque saison, d'après les statistiques réelles.</p> : <>
          <p>{cer.awards.filter((a: any) => a.winner === null).length} récompense(s) en attente. {role !== "mfa" && <span className="muted">Seul le Directeur de la MFA choisit les lauréats.</span>}</p>
          {msg && <p className="confirm">{msg}</p>}
          {cer.awards.map((a: any) => (
            <div key={a.key} style={{ borderTop: "1px solid rgba(255,255,255,.1)", padding: "8px 0" }}>
              <div className="row-between"><strong>{a.name}</strong>
                <span>{a.winner !== null ? <span className="ok">Lauréat : {a.nominees[a.winner].name}</span> : <button className="btn" onClick={() => setOpen(open === a.key ? null : a.key)}>{open === a.key ? "Fermer" : "Voir les nominés"}</button>}</span></div>
              {(open === a.key || a.winner !== null) && <Table rows={a.nominees.map((x: any, i: number) => ({ ...x, i }))} cols={[
                { head: "Nominé", cell: (x: any) => <span>{a.winner === x.i ? "🏆 " : ""}<PlayerLink uid={x.player_uid}>{x.name}</PlayerLink></span> }, { head: "Club", cell: (x: any) => x.club }, { head: "Poste", cell: (x: any) => x.pos }, { head: "GEN", cell: (x: any) => x.gen },
                { head: "Statistiques", cell: (x: any) => x.stats }, { head: "Raison", cell: (x: any) => x.reason },
                { head: "", cell: (x: any) => a.winner === null && role === "mfa" ? <button className="btn primary" onClick={() => void choose(a.key, x.i)}>Désigner</button> : null },
              ]} />}
            </div>
          ))}
        </>}
      </Card>
      <Card wide title="Palmarès">
        <Table rows={st.data?.history ?? []} empty="Aucune récompense décernée pour l'instant." cols={[
          { head: "Saison", cell: (r: any) => r.season }, { head: "Récompense", cell: (r: any) => r.award }, { head: "Lauréat", cell: (r: any) => <PlayerLink uid={r.player_uid}>{r.winner}</PlayerLink> }, { head: "Club", cell: (r: any) => r.club }, { head: "", cell: (r: any) => r.by_default ? "attribuée par défaut" : "" },
        ]} />
      </Card>
    </>
  );
}

export function AwardsList({ kind, uid }: { kind: "player" | "club"; uid: string }) {
  const { status } = useGame();
  const st = useLoad(() => (status?.started ? sim.awardsOf(kind, uid) : Promise.resolve([])), [uid, status?.date]);
  if (!st.data?.length) return null;
  return <Card title="Récompenses"><ul>{st.data.map((a: any, i: number) => <li key={i}>{a.season} — {a.award}{kind === "club" ? ` (${a.winner})` : ""}</li>)}</ul></Card>;
}
