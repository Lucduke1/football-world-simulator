import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { useMode } from "../theme/mode";

/** Valeur retardée : évite une requête par frappe dans les recherches. */
export function useDebounced<T>(v: T, ms = 180): T {
  const [d, setD] = useState(v);
  useEffect(() => { const t = setTimeout(() => setD(v), ms); return () => clearTimeout(t); }, [v, ms]);
  return d;
}
const STEP = 80;

/** Charge des données à la demande ; recharge quand `deps` change. */
export function useLoad<T>(f: () => Promise<T>, deps: unknown[]): { data: T | null; error: string | null; reload: () => void } {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tick, setTick] = useState(0);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const run = useCallback(f, deps);
  useEffect(() => { let alive = true; run().then((d) => alive && (setData(d), setError(null))).catch((e) => alive && setError(String(e))); return () => { alive = false; }; }, [run, tick]);
  return { data, error, reload: () => setTick((t) => t + 1) };
}

export interface Col<T> { head: string; cell: (row: T) => ReactNode; className?: string }

/** Tableau commun. `card` : présentation en cartes proposée par le mode PLAYER ; toutes les colonnes restent accessibles en vue tableau. Les longues listes se complètent au défilement. */
export function Table<T>({ rows, cols, onRow, empty, card, rowClass }: { rows: T[]; cols: Col<T>[]; onRow?: (r: T) => void; empty?: string; card?: (r: T) => ReactNode; rowClass?: (r: T, i: number) => string | undefined }) {
  const player = useMode() === "player";
  const [flat, setFlat] = useState(false);
  const [n, setN] = useState(STEP);
  const end = useRef<HTMLDivElement>(null);
  const more = rows.length > n;
  useEffect(() => {
    if (!more || !end.current) return;
    const o = new IntersectionObserver((e) => { if (e.some((x) => x.isIntersecting)) setN((k) => k + STEP); }, { rootMargin: "700px" });
    o.observe(end.current);
    return () => o.disconnect();
  }, [more, n]);
  if (!rows.length) return <p className="muted">{empty ?? "Aucune donnée."}</p>;
  const shown = more ? rows.slice(0, n) : rows;
  const cards = player && card && !flat;
  return (
    <>
      {player && card && <div className="view-switch" role="group" aria-label="Présentation"><button className={flat ? "" : "on"} onClick={() => setFlat(false)}>Cartes</button><button className={flat ? "on" : ""} onClick={() => setFlat(true)}>Tableau</button></div>}
      {cards ? <div className="pcards">{shown.map((r, i) => <button key={i} className="pcard" onClick={() => onRow?.(r)}>{card(r)}</button>)}</div> : (
        <div className="scroll-x">
          <table className="table compact">
            <thead><tr>{cols.map((c, i) => <th key={i} className={c.className}>{c.head}</th>)}</tr></thead>
            <tbody>{shown.map((r, i) => <tr key={i} className={[onRow ? "clickable" : "", rowClass?.(r, i) ?? ""].join(" ").trim() || undefined} onClick={onRow ? () => onRow(r) : undefined}>{cols.map((c, j) => <td key={j} className={c.className}>{c.cell(r)}</td>)}</tr>)}</tbody>
          </table>
        </div>
      )}
      {more && <div ref={end} className="more"><button className="link" onClick={() => setN(rows.length)}>Afficher les {rows.length - n} lignes suivantes</button></div>}
    </>
  );
}

export function Card({ title, children, wide, actions }: { title?: string; children: ReactNode; wide?: boolean; actions?: ReactNode }) {
  return (
    <section className={"card" + (wide ? " wide" : "")}>
      {(title || actions) && <div className="row-between"><h2>{title}</h2>{actions}</div>}
      {children}
    </section>
  );
}

export function Msg({ m }: { m: { ok: boolean; text: string } | null }) {
  return m ? <p className={m.ok ? "ok" : "error"} role="status">{m.text}</p> : null;
}

export function Pager({ offset, limit, total, onChange }: { offset: number; limit: number; total: number; onChange: (o: number) => void }) {
  return (
    <div className="pager">
      <button className="btn" disabled={offset === 0} onClick={() => onChange(Math.max(0, offset - limit))}>‹ Précédent</button>
      <span className="muted">{total ? `${offset + 1}–${Math.min(total, offset + limit)} sur ${total}` : "0"}</span>
      <button className="btn" disabled={offset + limit >= total} onClick={() => onChange(offset + limit)}>Suivant ›</button>
    </div>
  );
}

export const Gen = ({ v }: { v: number }) => <span className={"gen gen-" + (v >= 80 ? "a" : v >= 70 ? "b" : v >= 60 ? "c" : "d")}>{v}</span>;
