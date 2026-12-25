import type { AppInfo } from "../../ipc/api";
import { ModePicker } from "../../theme/mode";

export function SettingsPage({ info }: { info: AppInfo | null }) {
  return (
    <><section className="card wide">
      <h1>Mode graphique</h1>
      <p className="muted">Le changement est immédiat. Il ne touche ni la page en cours ni vos parties.</p>
      <ModePicker />
    </section>
    <section className="card">
      <h1>Paramètres</h1>
      <dl className="facts">
        <dt>Version du logiciel</dt><dd>{info?.version ?? "—"}</dd>
        <dt>Dossier des mondes</dt><dd className="mono">{info?.worlds_dir ?? "—"}</dd>
        <dt>Dossier des bacs à sable</dt><dd className="mono">{info?.sandboxes_dir ?? "—"}</dd>
        <dt>Journal technique</dt><dd className="mono">{info?.log_path ?? "—"}</dd>
        <dt>Langue</dt><dd>Français</dd>
      </dl>
    </section></>
  );
}
