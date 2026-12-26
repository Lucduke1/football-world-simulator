import { useEffect, useState } from "react";
import { api, isTauri, type AppInfo, type WorldFile } from "../../ipc/api";
import { sim, type ClubRow } from "../../ipc/sim";
import { type Role } from "../../i18n/fr";
import { ImportPage } from "../import/ImportPage";
import { MandatePicker } from "../game/V10";
import { ModePicker, useChosenMode } from "../../theme/mode";

type Panel = "menu" | "new" | "continue" | "base" | "options" | "pick";

interface Props { info: AppInfo | null; role: Role; onEnter: (opts?: { role?: Role; club?: string | null; page?: string }) => void; refresh: () => Promise<void> }

export function Launcher({ info, role, onEnter, refresh }: Props) {
  const chosen = useChosenMode();
  // Premier lancement : le choix du mode reste affiché jusqu'à confirmation.
  const [ask, setAsk] = useState(chosen === null);
  const [panel, setPanel] = useState<Panel>("menu");
  const [files, setFiles] = useState<WorldFile[]>([]);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const [name, setName] = useState("Ma carrière");
  const [seed, setSeed] = useState("2027");
  // Base de la King's League : active par défaut dans une nouvelle partie ; pour une base importée, elle ne remplace rien sans accord.
  const [kings, setKings] = useState(() => localStorage.getItem("fws-kings") !== "0");
  const [kingsImport, setKingsImport] = useState(false);
  const chooseKings = (on: boolean) => { setKings(on); try { localStorage.setItem("fws-kings", on ? "1" : "0"); } catch { /* stockage indisponible */ } };
  const kingsBox = <label className="field" style={{ display: "flex", gap: 10, alignItems: "flex-start" }}><input type="checkbox" checked={kings} onChange={(e) => chooseKings(e.target.checked)} style={{ width: "auto", marginTop: 3 }} /><span><strong>Base King's League d'Osiris</strong><br /><small className="muted">Les 20 clubs et leurs 439 joueurs, avec leurs GEN, budgets, dettes et contrats. Décochez pour une King's League entièrement générée.</small></span></label>;
  const [list, setList] = useState<[string, string][]>([]);
  const [nations, setNations] = useState<[string, string][]>([]);
  const [clubs, setClubs] = useState<ClubRow[]>([]);

  const load = async () => { if (isTauri()) setFiles(await api.listWorlds()); };
  useEffect(() => { void load().catch((e) => setMsg({ ok: false, text: String(e) })); }, [panel]);
  const run = async (f: () => Promise<void>) => { setBusy(true); setMsg(null); try { await f(); } catch (e) { setMsg({ ok: false, text: String(e) }); } setBusy(false); };

  const seedNum = Number(seed);
  const valid = name.trim().length > 0 && Number.isSafeInteger(seedNum) && seedNum >= 0;

  const startNew = () => run(async () => {
    await api.createWorld(name.trim(), seedNum);
    await sim.start(kings);
    await refresh();
    await preparePick();
  });

  const preparePick = async () => { setClubs(await sim.clubs("")); setNations((await sim.mandates()).nations); setList([]); setPanel("pick"); };
  const loadClubs = async () => { setClubs(await sim.clubs("")); };

  const finishPick = () => run(async () => {
    if (list.length) await sim.mandatesSet(list);
    await refresh();
    onEnter({ role: list.length ? (list[0][0] as Role) : "observer" });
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
    <button key={p} className="tile menu-tile" onClick={() => { setPanel(p); setMsg(null); if (p === "base") void api.closeWorld().then(refresh).catch(() => {}); }}>
      <span className="menu-ico">{icon}</span><b>{title}</b><small className="muted">{sub}</small>
    </button>
  );
  const back = <button className="btn" onClick={() => { setPanel("menu"); setMsg(null); }}>← Menu principal</button>;
  const msgEl = msg && <p className={msg.ok ? "ok" : "error"} role="status">{msg.text}</p>;

  return (
    <div className="launcher">
      <div className="launcher-in">
        <header className="launcher-head">
          <div className="logo big">FWS</div>
          <h1>Football World Simulator</h1>
          <p className="muted" style={{ margin: "6px 0 0" }}>L'univers de Miréva · simulation de gestion du football · v{info?.version ?? ""}</p>
        </header>

        {ask && (
          <section className="card">
            <h2>Choisissez votre mode graphique</h2>
            <ModePicker />
            <div className="row-between"><p className="muted">Modifiable à tout moment dans les paramètres.</p><button className="btn primary" disabled={!chosen} onClick={() => setAsk(false)}>Continuer</button></div>
          </section>
        )}

        {!ask && panel === "menu" && (
          <>
            <div className="tiles menu-tiles">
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
            <p className="muted">La base préchargée contient la pyramide de Miréva (512 clubs, divisions 1 à 9), la base mondiale (59 clubs étrangers, 52 clubs européens fictifs, 80 sélections) et les centres de formation. Les données non fournies sont générées et marquées comme telles.</p>
            <div className="form" style={{ flexWrap: "wrap" }}>
              <label className="field"><span>Nom de la partie</span><input value={name} maxLength={80} onChange={(e) => setName(e.target.value)} /></label>
              <label className="field"><span>Graine (aléatoire reproductible)</span><input value={seed} inputMode="numeric" onChange={(e) => setSeed(e.target.value)} /></label>
            </div>
            {kingsBox}
            <p className="muted">Une partie est un fichier distinct de la base : en créer une nouvelle n'écrase jamais une ancienne carrière (un nom déjà pris est refusé).</p>
            {msgEl}
            <button className="btn primary" disabled={!isTauri() || busy || !valid} onClick={() => void startNew()}>{busy ? "Création en cours…" : "Créer et choisir mes responsabilités"}</button>
          </section>
        )}

        {panel === "pick" && (
          <section className="card">
            <h2>Choisissez vos responsabilités</h2>
            <MandatePicker clubs={clubs} nations={nations} list={list} onChange={setList} />
            <p className="muted">Vous pourrez en ajouter ou en quitter en cours de carrière. Sans la fonction de Directeur de la MFA, l'institution décide seule des montées et descentes.</p>
            {msgEl}
            <button className="btn primary" disabled={busy || !list.length} onClick={() => void finishPick()}>Commencer la partie</button> <button className="btn" disabled={busy} onClick={() => void finishPick()} hidden={list.length > 0}>Commencer en simple observateur</button>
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
            {info?.world && <section className="card"><label style={{ display: "flex", gap: 10, marginBottom: 12 }}><input type="checkbox" checked={kingsImport} onChange={(e) => setKingsImport(e.target.checked)} style={{ width: "auto" }} /><span>Remplacer les effectifs de King's League du fichier par la base intégrée au jeu</span></label><div className="row-between"><span>Partie créée : <strong>{info.world.name}</strong></span><button className="btn primary" disabled={busy} onClick={() => void run(async () => { await sim.start(kingsImport); await refresh(); await preparePick(); })}>Démarrer une partie avec cette base</button></div>{msgEl}</section>}
          </>
        )}

        {panel === "options" && (
          <section className="card">
            <div className="row-between"><h2>Options</h2>{back}</div>
            <ModePicker />
            <h3>Base de données des nouvelles parties</h3>
            {kingsBox}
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
