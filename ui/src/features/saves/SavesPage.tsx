import { useEffect, useState } from "react";
import { api, isTauri, type Manifest, type SavesOverview, type SnapshotKind, type WorldInfo } from "../../ipc/api";

interface Props { world: WorldInfo | null; onChange: () => Promise<void> }

const fmtDate = (iso: string) => new Date(iso).toLocaleString("fr-FR", { dateStyle: "medium", timeStyle: "short" });
const fmtSize = (b: number) => (b < 1024 * 1024 ? `${Math.max(1, Math.round(b / 1024))} Ko` : `${(b / 1024 / 1024).toFixed(1)} Mo`);

export function SavesPage({ world, onChange }: Props) {
  const [data, setData] = useState<SavesOverview | null>(null);
  const [label, setLabel] = useState("");
  const [sandbox, setSandbox] = useState("");
  const [confirming, setConfirming] = useState<string | null>(null);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const load = async () => { if (isTauri() && world) setData(await api.savesOverview()); else setData(null); };
  useEffect(() => { void load().catch((e) => setMsg({ ok: false, text: String(e) })); }, [world?.uid, world?.name, world?.provenance]);

  const run = async (f: () => Promise<unknown>, ok: string) => {
    try { await f(); setMsg({ ok: true, text: ok }); setConfirming(null); await onChange(); await load(); }
    catch (e) { setMsg({ ok: false, text: String(e) }); setConfirming(null); }
  };

  if (!world) {
    return <section className="card coming"><h1>Sauvegardes</h1><p className="muted">Ouvrez d'abord un monde depuis l'Accueil.</p></section>;
  }

  const row = (m: Manifest, kind: SnapshotKind, loadLabel: string) => {
    const key = kind + "/" + m.id;
    return (
      <div className="snap" key={key}>
        <div><strong>{m.label || "Sans nom"}</strong></div>
        <div className="snap-actions">
          <button className="btn" onClick={() => void run(() => api.verifySnapshot(kind, m.id), `« ${m.label} » est intacte.`)}>Vérifier</button>
          {confirming === key ? (
            <>
              <span className="confirm">L'état actuel ira dans la corbeille.</span>
              <button className="btn primary" onClick={() => void run(() => api.loadSnapshot(kind, m.id), `« ${m.label} » chargée. L'état précédent est dans la corbeille.`)}>Confirmer</button>
              <button className="btn" onClick={() => setConfirming(null)}>Annuler</button>
            </>
          ) : (
            <button className="btn" onClick={() => setConfirming(key)}>{loadLabel}</button>
          )}
        </div>
        <div className="snap-meta">
          Créée le {fmtDate(m.created_at_utc)} · monde « {m.world_name} » au {m.world_date} · schéma v{m.schema_version} · {fmtSize(m.bytes)}
        </div>
      </div>
    );
  };

  return (
    <div className="grid">
      <section className="card">
        <h1>Sauvegardes</h1>
        <p className="lead">Monde ouvert : <strong>{world.name}</strong>.</p>
        <p className="muted">Charger une sauvegarde ne détruit jamais l'état actuel : il part dans la corbeille et reste récupérable {data?.trash_days ?? 30} jours.</p>
        {msg && <p className={msg.ok ? "ok" : "error"} role="status">{msg.text}</p>}
      </section>

      <section className="card">
        <h2>Créer un point de restauration</h2>
        <form className="form" onSubmit={(e) => { e.preventDefault(); void run(() => api.createRestorePoint(label), "Point de restauration créé."); setLabel(""); }}>
          <label>Nom<input value={label} onChange={(e) => setLabel(e.target.value)} maxLength={120} placeholder="Avant la décision MFA…" /></label>
          <button className="btn primary" disabled={!label.trim()}>Créer</button>
        </form>
      </section>

      <section className="card wide">
        <h2>Points de restauration</h2>
        {data?.restore.length ? data.restore.map((m) => row(m, "restore", "Charger")) : <p className="muted">Aucun point de restauration.</p>}
      </section>

      <section className="card">
        <h2>Corbeille</h2>
        <p className="muted">États quittés lors d'un chargement. Supprimés automatiquement après {data?.trash_days ?? 30} jours.</p>
        {data?.trash.length ? data.trash.map((m) => row(m, "trash", "Récupérer")) : <p className="muted">Corbeille vide.</p>}
      </section>

      <section className="card">
        <h2>Sauvegardes automatiques</h2>
        <p className="muted">Créées après chaque avancée du temps ({data?.autosaves_kept ?? 5} dernières conservées). L'avancée du temps arrive en V0.15.</p>
        {data?.auto.length ? data.auto.map((m) => row(m, "auto", "Charger")) : <p className="muted">Aucune sauvegarde automatique pour l'instant.</p>}
      </section>

      {world.provenance !== "sandbox" && (
        <section className="card">
          <h2>Bac à sable</h2>
          <p className="muted">Copie indépendante de ce monde pour faire des essais. Ce qui s'y passe ne touche jamais le monde principal.</p>
          <form className="form" onSubmit={(e) => { e.preventDefault(); void run(() => api.createSandbox(sandbox), "Bac à sable créé : ouvrez-le depuis l'Accueil."); setSandbox(""); }}>
            <label>Nom<input value={sandbox} onChange={(e) => setSandbox(e.target.value)} maxLength={80} /></label>
            <button className="btn" disabled={!sandbox.trim()}>Créer le bac à sable</button>
          </form>
        </section>
      )}

      <section className="card wide"><p className="snap-meta mono">Dossier : {data?.folder ?? "—"}</p></section>
    </div>
  );
}
