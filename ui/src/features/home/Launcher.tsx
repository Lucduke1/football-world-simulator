import { useEffect, useState } from "react";
import { api, isTauri, type AppInfo, type WorldFile } from "../../ipc/api";
import { sim, type ClubRow } from "../../ipc/sim";
import { fr, type Role } from "../../i18n/fr";
import { ImportPage } from "../import/ImportPage";

type Panel = "menu" | "new" | "continue" | "base" | "options" | "pick";
const CLUB_ROLES: Role[] = ["president", "sporting_director", "coach"];

interface Props { info: AppInfo | null; role: Role; onEnter: (opts?: { role?: Role; club?: string | null; page?: string }) => void; refresh: () => Promise<void> }

export function Launcher({ info, role, onEnter, refresh }: Props) {
  const [panel, setPanel] = useState<Panel>("menu");
  const [files, setFiles] = useState<WorldFile[]>([]);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [name, setName] = useState("Ma carrière");
  const [seed, setSeed] = useState("2027");
  const [pickRole, setPickRole] = useState<Role>("president");
  const [clubs, setClubs] = useState<ClubRow[]>([]);
  const [q, setQ] = useState("");
  const [chosen, setChosen] = useState<string | null>(null);

  const load = async () => { if (isTauri()) setFiles(await api.listWorlds()); };
  useEffect(() => { void load().catch((e) => setMsg({ ok: false, text: String(e) })); }, [panel]);
  const run = async (f: () => Promise<void>) => { setBusy(true); setMsg(null); try { await f(); } catch (e) { setMsg({ ok: false, text: String(e) }); } setBusy(false); };

  const seedNum = Number(seed);
  const valid = name.trim().length > 0 && Number.isSafeInteger(seedNum) && seedNum >= 0;

  const startNew = () => run(async () => {
    await api.createWorld(name.trim(), seedNum);
    await sim.start();
    await refresh();
    setClubs(await sim.clubs(""));
    setPanel("pick");
  });

  const loadClubs = async () => { setClubs(await sim.clubs("")); };

  const finishPick = () => run(async () => {
    if (CLUB_ROLES.includes(pickRole) && chosen) {
      await sim.setControl(chosen, true);
      const st = await sim.status();
      for (const [u] of st.controlled) if (u !== chosen) { try { await sim.setControl(u, false); } catch { /* garder au moins un club */ } }
    }
    await refresh();
    onEnter({ role: pickRole, club: CLUB_ROLES.includes(pickRole) ? chosen : null });
  });

  const resume = (f: WorldFile) => run(async () => {
    await api.openWorld(f.file_name, f.folder);
    await refresh();
    onEnter();
  });

  const remove = (f: WorldFile) => run(async () => {
    if (!confirm(`Supprimer la partie « ${f.world_name ?? f.file_name} » ?\n\nElle sera déplacée dans le dossier Corbeille de vos mondes (aucune donnée n'est détruite).`)) return;
    const r = await api.deleteWorld(f.file_name, f.folder);
    setMsg({ ok: true, text: r });
    await refresh();
    await load();
  });

  const fmt = (iso: string | null) => (iso ? new Date(iso.replace(" ", "T") + (iso.includes("Z") ? "" : "Z")).toLocaleString("fr-FR") : "—");
  const tile = (p: Panel, title: string, sub: string, icon: string) => (
    <button key={p} className="tile" style={{ minHeight: 120, flexDirection: "column", alignItems: "flex-start", gap: 6, textAlign: "left" }} onClick={() => { setPanel(p); setMsg(null); if (p === "base") void api.closeWorld().then(refresh).catch(() => {}); }}>
      <span style={{ fontSize: 28 }}>{icon}</span><b style={{ fontSize: 18 }}>{title}</b><small className="muted">{sub}</small>
    </button>
  );
  const back = <button className="btn" onClick={() => { setPanel("menu"); setMsg(null); }}>← Menu principal</button>;
  const shown = clubs.filter((c) => !q || c.name.toLowerCase().includes(q.toLowerCase()) || c.city.toLowerCase().includes(q.toLowerCase())).slice(0, 80);
  const msgEl = msg && <p className={msg.ok ? "ok" : "error"} role="status">{msg.text}</p>;

  return (
    <div style={{ display: "grid", placeItems: "center", minHeight: "100vh", padding: 24 }}>
      <div style={{ width: "100%", maxWidth: 980, display: "grid", gap: 20 }}>
        <header style={{ textAlign: "center", padding: "24px 0 4px" }}>
          <div className="logo" style={{ width: 64, height: 64, fontSize: 20, margin: "0 auto 12px" }}>FWS</div>
          <h1 style={{ fontSize: 40, margin: 0, letterSpacing: ".02em" }}>Football World Simulator</h1>
          <p className="muted" style={{ margin: "6px 0 0" }}>L'univers de Miréva · simulation de gestion du football · v{info?.version ?? ""}</p>
        </header>

        {panel === "menu" && (
          <>
            <div className="tiles" style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(210px, 1fr))", gap: 14 }}>
              {tile("new", "Nouvelle partie", "Créer une carrière avec la base préchargée de Miréva", "★")}
              {tile("continue", "Continuer", "Reprendre une partie enregistrée", "▶")}
              {tile("base", "Charger une base", "Importer, vérifier et prévisualiser une base de données", "⇪")}
              {tile("options", "Options", "Paramètres, sauvegardes, version du jeu", "⚙")}
            </div>
            {info?.world && <section className="card"><div className="row-between"><span>Partie ouverte : <strong>{info.world.name}</strong> · {info.world.current_date}</span><button className="btn primary" onClick={() => onEnter()}>Retourner au jeu</button></div></section>}
          </>
        )}

        {panel === "new" && (
          <section className="card">
            <div className="row-between"><h2>Nouvelle partie</h2>{back}</div>
            <p className="muted">La base préchargée contient la pyramide de Miréva (512 clubs, divisions 1 à 9), la base mondiale (59 clubs étrangers) et les centres de formation. Les données non fournies sont générées et marquées comme telles.</p>
            <div className="form" style={{ flexWrap: "wrap" }}>
              <label className="field"><span>Nom de la partie</span><input value={name} maxLength={80} onChange={(e) => setName(e.target.value)} /></label>
              <label className="field"><span>Graine (aléatoire reproductible)</span><input value={seed} inputMode="numeric" onChange={(e) => setSeed(e.target.value)} /></label>
              <label className="field"><span>Rôle</span><select value={pickRole} onChange={(e) => setPickRole(e.target.value as Role)}>{(Object.keys(fr.roles) as Role[]).map((r) => <option key={r} value={r}>{fr.roles[r]}</option>)}</select></label>
            </div>
            <p className="muted">Une partie est un fichier distinct de la base : en créer une nouvelle n'écrase jamais une ancienne carrière (un nom déjà pris est refusé).</p>
            {msgEl}
            <button className="btn primary" disabled={!isTauri() || busy || !valid} onClick={() => void startNew()}>{busy ? "Création en cours…" : "Créer et choisir mon club"}</button>
          </section>
        )}

        {panel === "pick" && (
          <section className="card">
            <h2>{CLUB_ROLES.includes(pickRole) ? "Choisissez votre club" : "Prêt"}</h2>
            {CLUB_ROLES.includes(pickRole) ? <>
              <input placeholder="Rechercher un club ou une ville" value={q} onChange={(e) => setQ(e.target.value)} />
              <div style={{ maxHeight: 360, overflow: "auto", display: "grid", gap: 4, margin: "10px 0" }}>
                {shown.map((c) => <button key={c.uid} className="btn" style={{ textAlign: "left", borderColor: chosen === c.uid ? "var(--accent-2)" : undefined }} onClick={() => setChosen(c.uid)}>{c.name} <span className="muted">— {c.division} {c.group} · {c.city}</span></button>)}
              </div>
            </> : <p>Le rôle <strong>{fr.roles[pickRole]}</strong> ne gère pas de club : vous pourrez parcourir tout l'univers.</p>}
            {msgEl}
            <button className="btn primary" disabled={busy || (CLUB_ROLES.includes(pickRole) && !chosen)} onClick={() => void finishPick()}>Commencer la partie</button>
          </section>
        )}

        {panel === "continue" && (
          <section className="card">
            <div className="row-between"><h2>Continuer</h2>{back}</div>
            {msgEl}
            {files.length === 0 ? <p className="muted">Aucune partie enregistrée.</p> : (
              <ul className="list">
                {files.map((f) => (
                  <li key={f.folder + f.file_name} style={{ alignItems: "center" }}>
                    <span>
                      <strong>{f.world_name ?? "Fichier illisible"}</strong>
                      {f.folder === "sandboxes" && <span className="tag tag-sandbox" style={{ marginLeft: 8 }}>Bac à sable</span>}
                      <div className="muted" style={{ fontSize: 13 }}>
                        {f.season ? `Saison ${f.season}/${f.season + 1} · ${f.date} · ` : "Partie non commencée · "}
                        {f.clubs.length ? `Club : ${f.clubs.slice(0, 3).join(", ")}${f.clubs.length > 3 ? "…" : ""} · ` : ""}
                        Dernière sauvegarde : {fmt(f.saved_at)}
                      </div>
                    </span>
                    <span className="form"><button className="btn primary" disabled={busy || !f.world_name} onClick={() => void resume(f)}>Reprendre</button><button className="btn" disabled={busy} onClick={() => void remove(f)}>Supprimer</button></span>
                  </li>
                ))}
              </ul>
            )}
          </section>
        )}

        {panel === "base" && (
          <>
            <div className="row-between">{back}</div>
            <p className="muted">Importez un fichier Excel/CSV/JSON : l'aperçu, la compatibilité et les erreurs s'affichent avant toute création. Le résultat est une <strong>nouvelle</strong> partie ; vos carrières existantes ne sont jamais modifiées.</p>
            <ImportPage world={info?.world ?? null} role={role} onChange={async () => { await refresh(); await loadClubs().catch(() => {}); }} />
            {info?.world && <section className="card"><div className="row-between"><span>Partie créée : <strong>{info.world.name}</strong></span><button className="btn primary" disabled={busy} onClick={() => void run(async () => { await sim.start(); await refresh(); setClubs(await sim.clubs("")); setPanel("pick"); })}>Démarrer une partie avec cette base</button></div>{msgEl}</section>}
          </>
        )}

        {panel === "options" && (
          <section className="card">
            <div className="row-between"><h2>Options</h2>{back}</div>
            <dl className="facts"><dt>Version du jeu</dt><dd>{info?.version}</dd><dt>Dossier des parties</dt><dd className="mono">{info?.worlds_dir}</dd><dt>Bacs à sable</dt><dd className="mono">{info?.sandboxes_dir}</dd><dt>Journal</dt><dd className="mono">{info?.log_path}</dd></dl>
            <div className="form">
              <button className="btn" onClick={() => onEnter({ page: "parametres" })}>Paramètres</button>
              <button className="btn" disabled={!info?.world} onClick={() => onEnter({ page: "sauvegardes" })}>Gestion des sauvegardes</button>
            </div>
            <p className="muted">Les sauvegardes (points de restauration, automatiques, corbeille de 30 jours) concernent la partie ouverte : ouvrez-en une via « Continuer ».</p>
          </section>
        )}
      </div>
    </div>
  );
}
