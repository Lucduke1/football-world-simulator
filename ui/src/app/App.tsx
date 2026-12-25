import { useCallback, useEffect, useState } from "react";
import { api, isTauri, type AppInfo, type WorldInfo } from "../ipc/api";
import { PAGES } from "./pages";
import { fr, type Role } from "../i18n/fr";
import { HomePage } from "../features/home/HomePage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { ComingPage } from "../features/coming/ComingPage";
import { SavesPage } from "../features/saves/SavesPage";
import { ImportPage } from "../features/import/ImportPage";

export function App() {
  const [page, setPage] = useState("accueil");
  const [role, setRole] = useState<Role>("observer");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    if (!isTauri()) return;
    try { setInfo(await api.appInfo()); setError(null); } catch (e) { setError(String(e)); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);

  const world: WorldInfo | null = info?.world ?? null;
  const current = PAGES.find((p) => p.id === page)!;

  return (
    <div className="shell">
      <aside className="sidebar" aria-label="Navigation principale">
        <div className="brand">Football World<br /><span>Simulator</span></div>
        <nav>
          {PAGES.map((p) => (
            <button key={p.id} className={"nav-item" + (p.id === page ? " active" : "")} onClick={() => setPage(p.id)}
              aria-current={p.id === page ? "page" : undefined}>
              <span className="nav-icon" aria-hidden>{p.icon}</span>
              <span>{p.label}</span>
              {p.arrives && <span className="nav-badge" title={`Arrive en ${p.arrives}`}>{p.arrives}</span>}
            </button>
          ))}
        </nav>
        <div className="sidebar-foot">v{info?.version ?? "0.1.0"}</div>
      </aside>

      <div className="main">
        <header className="topbar">
          <div className="topbar-world">
            {world ? <><strong>{world.name}</strong><span className={"tag tag-" + world.provenance}>{fr.provenance[world.provenance]}</span></>
                   : <span className="muted">Aucun monde ouvert</span>}
          </div>
          <div className="topbar-date" title="Date du monde">{world ? formatDate(world.current_date) : "—"}</div>
          <label className="topbar-role">
            <span className="muted">Rôle</span>
            <select value={role} onChange={(e) => setRole(e.target.value as Role)}>
              {(Object.keys(fr.roles) as Role[]).map((r) => <option key={r} value={r}>{fr.roles[r]}</option>)}
            </select>
          </label>
          <button className="btn" disabled title="La progression du temps arrive en V0.15">Avancer le temps</button>
          <button className="btn icon" disabled title="Les notifications arrivent avec les premiers événements (V0.15)" aria-label="Notifications">🔔</button>
        </header>

        {!isTauri() && <div className="banner">Interface ouverte hors de l'application : les commandes du noyau ne sont pas disponibles.</div>}
        {error && <div className="banner error" role="alert">{error}</div>}

        <main className="content">
          {page === "accueil" && <HomePage info={info} role={role} onChange={refresh} />}
          {page === "parametres" && <SettingsPage info={info} />}
          {page === "sauvegardes" && <SavesPage world={world} onChange={refresh} />}
          {page === "import" && <ImportPage world={world} role={role} onChange={refresh} />}
          {!["accueil", "parametres", "sauvegardes", "import"].includes(page) && <ComingPage page={current} />}
        </main>
      </div>
    </div>
  );
}

function formatDate(iso: string): string {
  const [y, m, d] = iso.split("-").map(Number);
  const s = new Date(Date.UTC(y, m - 1, d)).toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  return s.charAt(0).toUpperCase() + s.slice(1);
}
