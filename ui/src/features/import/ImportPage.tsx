import { useState } from "react";
import { api, isTauri, type ColumnMapping, type Entity, type ImportOutcome, type ImportPreview, type WorldInfo } from "../../ipc/api";
import type { Role } from "../../i18n/fr";

interface Props { world: WorldInfo | null; role: Role; onChange: () => Promise<void> }

const ENTITY_LABEL: Record<Entity, string> = { club: "Clubs", player: "Joueurs", stadium: "Stades", staff: "Personnel" };

export function ImportPage({ world, role, onChange }: Props) {
  const [preview, setPreview] = useState<ImportPreview | null>(null);
  const [mappings, setMappings] = useState<(ColumnMapping | null)[]>([]);
  const [dirty, setDirty] = useState(false);
  const [busy, setBusy] = useState(false);
  const [overwrite, setOverwrite] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [officialName, setOfficialName] = useState("Miréva");
  const [officialSeed, setOfficialSeed] = useState("2027");
  const [outcome, setOutcome] = useState<ImportOutcome | null>(null);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [showAll, setShowAll] = useState(false);

  const act = async (f: () => Promise<void>) => {
    setBusy(true); setMsg(null);
    try { await f(); } catch (e) { setMsg({ ok: false, text: String(e) }); } finally { setBusy(false); setConfirming(false); }
  };

  const load = (p: ImportPreview) => { setPreview(p); setMappings(p.sheets.map((s) => s.mapping)); setDirty(false); setOutcome(null); };

  const onFile = (file: File) => void act(async () => {
    const buf = new Uint8Array(await file.arrayBuffer());
    load(await api.importPreview(file.name, Array.from(buf)));
  });

  const setEntity = (i: number, e: Entity | "") => {
    const next = [...mappings];
    next[i] = e === "" ? null : { entity: e, columns: preview!.sheets[i].headers.map(() => null) };
    setMappings(next); setDirty(true);
  };
  const setColumn = (i: number, c: number, key: string) => {
    const next = [...mappings];
    const m = next[i]!;
    next[i] = { ...m, columns: m.columns.map((v, j) => (j === c ? (key || null) : v === key && key ? null : v)) };
    setMappings(next); setDirty(true);
  };

  if (!isTauri()) return <section className="card"><h1>Import de données</h1><p className="muted">Disponible dans l'application.</p></section>;

  const errors = preview?.report.issues.filter((i) => i.severity === "error") ?? [];
  const warnings = preview?.report.issues.filter((i) => i.severity === "warning") ?? [];
  const canImport = !!preview && !dirty && errors.length === 0;
  const issuesShown = showAll ? preview?.report.issues ?? [] : (preview?.report.issues ?? []).slice(0, 30);

  return (
    <div className="grid">
      <section className="card wide">
        <h1>Import de données</h1>
        <p className="lead">Excel, CSV, texte ou JSON. Le fichier est analysé d'abord : rien n'est écrit sans votre confirmation.</p>
        <p className="muted">Aucune donnée manquante n'est inventée. Un point de restauration est créé et le fichier source est conservé avant chaque import.</p>
        <label className="btn primary file-btn">
          Choisir un fichier…
          <input type="file" accept=".xlsx,.xlsm,.xls,.ods,.csv,.tsv,.txt,.json" hidden disabled={busy}
            onChange={(e) => { const f = e.target.files?.[0]; if (f) onFile(f); e.target.value = ""; }} />
        </label>
        {busy && <span className="muted" style={{ marginLeft: 12 }}>Analyse en cours…</span>}
        {msg && <p className={msg.ok ? "ok" : "error"} role="status">{msg.text}</p>}
      </section>

      {preview && (
        <section className="card wide">
          <h2>{preview.file_name}</h2>
          <p>
            <strong>{preview.counts.club ?? 0}</strong> club(s) · <strong>{preview.counts.player ?? 0}</strong> joueur(s) ·{" "}
            <strong>{preview.counts.stadium ?? 0}</strong> stade(s) · <strong>{preview.counts.staff ?? 0}</strong> membre(s) du personnel
          </p>
          <p>
            <span className={errors.length ? "error" : "ok"}>{errors.length} erreur(s)</span> ·{" "}
            <span className={warnings.length ? "confirm" : "muted"}>{warnings.length} avertissement(s)</span>
            {errors.length > 0 && <span className="muted"> — corrigez le fichier puis rechoisissez-le.</span>}
          </p>
        </section>
      )}

      {preview?.sheets.map((s, i) => {
        const m = mappings[i];
        const summary = preview.report.sheets.find((x) => x.sheet === s.name);
        return (
          <section className="card wide" key={s.name}>
            <div className="row-between">
              <h2>Feuille « {s.name} » <span className="snap-meta">{s.rows} ligne(s), en-têtes ligne {s.header_row}</span></h2>
              <label className="inline">Contenu
                <select value={m?.entity ?? ""} onChange={(e) => setEntity(i, e.target.value as Entity | "")}>
                  <option value="">Ignorer cette feuille</option>
                  {(Object.keys(ENTITY_LABEL) as Entity[]).map((e) => <option key={e} value={e}>{ENTITY_LABEL[e]}</option>)}
                </select>
              </label>
            </div>
            {m && (
              <div className="scroll-x">
                <table className="table compact">
                  <thead>
                    <tr>{s.headers.map((h, c) => <th key={c}>{h || <em>(sans titre)</em>}</th>)}</tr>
                    <tr>
                      {s.headers.map((_, c) => (
                        <th key={c}>
                          <select value={m.columns[c] ?? ""} onChange={(e) => setColumn(i, c, e.target.value)}>
                            <option value="">— ignorée —</option>
                            {preview.fields[m.entity].map((f) => <option key={f.key} value={f.key}>{f.label}{f.required ? " *" : ""}</option>)}
                          </select>
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {s.sample.map(([row, cells]) => <tr key={row}>{s.headers.map((_, c) => <td key={c}>{cells[c] || <span className="muted">—</span>}</td>)}</tr>)}
                  </tbody>
                </table>
              </div>
            )}
            {summary && summary.entity && Object.entries(summary.empty_counts).some(([, n]) => n > 0) && (
              <p className="snap-meta">Champs vides : {Object.entries(summary.empty_counts).filter(([, n]) => n > 0).map(([k, n]) => `${preview.fields[summary.entity!].find((f) => f.key === k)?.label ?? k} (${n})`).join(", ")}</p>
            )}
          </section>
        );
      })}

      {preview && dirty && (
        <section className="card wide">
          <p className="confirm">La correspondance a changé : relancez l'analyse avant d'importer.</p>
          <button className="btn primary" disabled={busy} onClick={() => void act(async () => load(await api.importRemap(preview.token, mappings)))}>Analyser à nouveau</button>
        </section>
      )}

      {preview && !dirty && (
        <section className="card">
          <h2>Importer dans le monde ouvert</h2>
          {world ? (
            <>
              <p className="muted">Monde : <strong>{world.name}</strong>. Rôle : {role}.</p>
              <label className="check"><input type="checkbox" checked={overwrite} onChange={(e) => setOverwrite(e.target.checked)} /> Remplacer les valeurs existantes qui diffèrent (sinon : conservées et signalées)</label>
              {confirming ? (
                <div className="form">
                  <span className="confirm">Un point de restauration sera créé avant l'import.</span>
                  <button className="btn primary" disabled={busy} onClick={() => void act(async () => { const o = await api.importApply(preview.token, overwrite, role); setOutcome(o); setMsg({ ok: true, text: "Import terminé." }); await onChange(); })}>Confirmer l'import</button>
                  <button className="btn" onClick={() => setConfirming(false)}>Annuler</button>
                </div>
              ) : (
                <button className="btn primary" disabled={!canImport || busy} onClick={() => setConfirming(true)}>Importer</button>
              )}
            </>
          ) : <p className="muted">Ouvrez d'abord un monde depuis l'Accueil.</p>}
        </section>
      )}

      {preview && !dirty && (
        <section className="card">
          <h2>Créer le monde officiel</h2>
          {preview.official_problems.length > 0 ? (
            <>
              <p className="muted">Pas encore possible : les divisions 1 à 4 doivent compter leurs 128 clubs, tous nommés.</p>
              <ul className="problems">{preview.official_problems.map((p) => <li key={p}>{p}</li>)}</ul>
            </>
          ) : (
            <form className="form" onSubmit={(e) => { e.preventDefault(); void act(async () => { await api.createOfficialWorld(preview.token, officialName, Number(officialSeed)); setMsg({ ok: true, text: "Monde officiel créé et ouvert." }); await onChange(); }); }}>
              <label>Nom<input value={officialName} onChange={(e) => setOfficialName(e.target.value)} maxLength={120} /></label>
              <label>Graine<input value={officialSeed} onChange={(e) => setOfficialSeed(e.target.value)} inputMode="numeric" /></label>
              <button className="btn primary" disabled={!canImport || busy || !officialName.trim()}>Créer le monde officiel</button>
            </form>
          )}
        </section>
      )}

      {outcome && (
        <section className="card wide">
          <h2>Résultat de l'import</h2>
          <p>Ajoutés : {Object.entries(outcome.inserted).map(([k, n]) => `${n} ${k}`).join(", ") || "aucun"} · champs complétés : {outcome.fields_filled} · point de restauration : <span className="mono">{outcome.restore_point}</span></p>
          {outcome.conflicts.length > 0 && (
            <table className="table compact">
              <thead><tr><th>Élément</th><th>Champ</th><th>Valeur en place</th><th>Valeur du fichier</th><th>Résultat</th></tr></thead>
              <tbody>{outcome.conflicts.map((c, k) => <tr key={k}><td className="mono">{c.uid}</td><td>{c.field}</td><td>{c.existing}</td><td>{c.incoming}</td><td>{c.overwritten ? "remplacée" : "conservée"}</td></tr>)}</tbody>
            </table>
          )}
        </section>
      )}
      {preview && preview.report.issues.length > 0 && (
        <section className="card wide">
          <h2>Rapport</h2>
          <table className="table compact">
            <thead><tr><th>Gravité</th><th>Feuille</th><th>Ligne</th><th>Problème</th></tr></thead>
            <tbody>
              {issuesShown.map((x, k) => (
                <tr key={k}><td className={x.severity === "error" ? "error" : "confirm"}>{x.severity === "error" ? "Erreur" : "Avertissement"}</td><td>{x.sheet}</td><td>{x.row ?? "—"}</td><td>{x.message}</td></tr>
              ))}
            </tbody>
          </table>
          {preview.report.issues.length > 30 && <button className="btn" onClick={() => setShowAll(!showAll)}>{showAll ? "Réduire" : `Afficher les ${preview.report.issues.length}`}</button>}
        </section>
      )}

    </div>
  );
}
