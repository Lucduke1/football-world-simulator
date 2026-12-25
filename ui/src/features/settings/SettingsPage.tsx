import type { AppInfo } from "../../ipc/api";

export function SettingsPage({ info }: { info: AppInfo | null }) {
  return (
    <section className="card">
      <h1>Paramètres</h1>
      <dl className="facts">
        <dt>Version du logiciel</dt><dd>{info?.version ?? "—"}</dd>
        <dt>Dossier des mondes</dt><dd className="mono">{info?.worlds_dir ?? "—"}</dd>
        <dt>Dossier des bacs à sable</dt><dd className="mono">{info?.sandboxes_dir ?? "—"}</dd>
        <dt>Journal technique</dt><dd className="mono">{info?.log_path ?? "—"}</dd>
        <dt>Thème</dt><dd>Sombre (personnalisation en V0.27)</dd>
        <dt>Langue</dt><dd>Français</dd>
      </dl>
    </section>
  );
}
