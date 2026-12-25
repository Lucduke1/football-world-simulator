import type { PageDef } from "../../app/pages";

// Page non encore développée : elle le dit, et ne propose aucun bouton factice (§111).
export function ComingPage({ page }: { page: PageDef }) {
  return (
    <section className="card coming">
      <h1>{page.label}</h1>
      <p className="lead">Cette page arrive en <strong>{page.arrives}</strong>.</p>
      <p className="muted">{page.scope}</p>
    </section>
  );
}
