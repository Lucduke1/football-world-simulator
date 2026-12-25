import { useCallback, useEffect, useState, type ReactNode } from "react";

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

export function Table<T>({ rows, cols, onRow, empty }: { rows: T[]; cols: Col<T>[]; onRow?: (r: T) => void; empty?: string }) {
  if (!rows.length) return <p className="muted">{empty ?? "Aucune donnée."}</p>;
  return (
    <div className="scroll-x">
      <table className="table compact">
        <thead><tr>{cols.map((c, i) => <th key={i} className={c.className}>{c.head}</th>)}</tr></thead>
        <tbody>{rows.map((r, i) => <tr key={i} className={onRow ? "clickable" : undefined} onClick={onRow ? () => onRow(r) : undefined}>{cols.map((c, j) => <td key={j} className={c.className}>{c.cell(r)}</td>)}</tr>)}</tbody>
      </table>
    </div>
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
