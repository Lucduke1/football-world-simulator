import { useEffect, useState } from "react";
import { api, isTauri, type AppInfo, type EditEntry, type WorldFile } from "../../ipc/api";
import { fr, type Role } from "../../i18n/fr";

interface Props { info: AppInfo | null; role: Role; onChange: () => Promise<void> }

export function HomePage({ info, role, onChange }: Props) {
  const world = info?.world ?? null;
  const [files, setFiles] = useState<WorldFile[]>([]);
  const [log, setLog] = useState<EditEntry[]>([]);
  const [name, setName] = useState("");
  const [seed, setSeed] = useState(String(2027));
  const [rename, setRename] = useState("");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const load = async () => {
    if (!isTauri()) return;
    setFiles(await api.listWorlds());
    setLog(world ? await api.editLog() : []);
  };
  useEffect(() => { void load().catch((e) => setMsg({ ok: false, text: String(e) })); }, [world?.uid, world?.name]);

  const run = async (f: () => Promise<unknown>, ok: string) => {
    try { await f(); setMsg({ ok: true, text: ok }); await onChange(); await load(); }
    catch (e) { setMsg({ ok: false, text: String(e) }); }
  };

  const seedNum = Number(seed);
  const seedValid = Number.isSafeInteger(seedNum) && seedNum >= 0;

  return (
    <div className="grid">
      <section className="card">
        <h1>Accueil</h1>
        <p className="lead">Version 0.2 : socle technique et sauvegardes. Créez ou ouvrez un monde de développement.</p>
        <p className="muted">Le monde officiel ne pourra être créé qu'après l'import validé de vos données (V0.3).</p>
        {msg && <p className={msg.ok ? "ok" : "error"} role="status">{msg.text}</p>}
      </section>

      <section className="card">
        <h2>Nouveau monde de développement</h2>
        <form className="form" onSubmit={(e) => { e.preventDefault(); void run(() => api.createWorld(name, seedNum), "Monde créé."); setName(""); }}>
          <label>Nom<input value={name} onChange={(e) => setName(e.target.value)} maxLength={120} required /></label>
          <label>Graine<input value={seed} onChange={(e) => setSeed(e.target.value)} inputMode="numeric" /></label>
          <button className="btn primary" disabled={!isTauri() || !name.trim() || !seedValid}>Créer</button>
        </form>
      </section>

      <section className="card">
        <h2>Mondes enregistrés</h2>
        {files.length === 0 ? <p className="muted">Aucun monde pour l'instant.</p> : (
          <ul className="list">
            {files.map((f) => (
              <li key={f.folder + "/" + f.file_name}>
                <span className="mono">{f.file_name}{f.folder === "sandboxes" && <span className="tag tag-sandbox" style={{ marginLeft: 8 }}>Bac à sable</span>}</span>
                <button className="btn" onClick={() => void run(() => api.openWorld(f.file_name, f.folder), "Monde ouvert.")}>Ouvrir</button>
              </li>
            ))}
          </ul>
        )}
      </section>

      {world && (
        <section className="card">
          <h2>Monde ouvert</h2>
          <dl className="facts">
            <dt>Nom</dt><dd>{world.name}</dd>
            <dt>Provenance</dt><dd>{fr.provenance[world.provenance]}</dd>
            <dt>Graine racine</dt><dd className="mono">{world.root_seed}</dd>
            <dt>Monnaie</dt><dd>{world.currency}</dd>
            <dt>Schéma</dt><dd>v{world.schema_version} · moteur {world.engine_version}</dd>
          </dl>
          <form className="form" onSubmit={(e) => { e.preventDefault(); void run(() => api.renameWorld(rename, role), "Monde renommé et journalisé."); setRename(""); }}>
            <label>Renommer (rôle : {fr.roles[role]})<input value={rename} onChange={(e) => setRename(e.target.value)} maxLength={120} /></label>
            <button className="btn" disabled={!rename.trim()}>Renommer</button>
            <button type="button" className="btn" onClick={() => void run(() => api.closeWorld(), "Monde fermé.")}>Fermer le monde</button>
          </form>
        </section>
      )}

      {world && (
        <section className="card wide">
          <h2>Journal des actions</h2>
          <table className="table">
            <thead><tr><th>Jour</th><th>Auteur</th><th>Rôle</th><th>Donnée</th><th>Avant</th><th>Après</th></tr></thead>
            <tbody>
              {log.map((e, i) => (
                <tr key={i}><td>{e.world_day}</td><td>{e.actor}</td><td>{e.role}</td><td className="mono">{e.entity}.{e.field}</td><td>{e.old_value ?? "—"}</td><td>{e.new_value ?? "—"}</td></tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </div>
  );
}
