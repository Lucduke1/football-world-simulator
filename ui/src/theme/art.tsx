import { memo } from "react";

/** Teinte propre à un club ou une sélection, tirée de son nom (la même que celle de son écusson). */
export const hueOf = (name: string) => { let h = 0; for (const ch of name) h = (h * 31 + ch.charCodeAt(0)) % 360; return h; };

/** Stade de nuit vu des tribunes : dessin vectoriel fixe, teinté par les couleurs du club actif. */
export const Scene = memo(function Scene() {
  return (
    <svg className="scene" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMax slice" aria-hidden>
      <defs>
        <linearGradient id="sc-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#050a12" /><stop offset="1" stopColor="#12304a" /></linearGradient>
        <linearGradient id="sc-turf" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#1d7a45" /><stop offset="1" stopColor="#07301c" /></linearGradient>
        <radialGradient id="sc-lamp"><stop offset="0" stopColor="#fff" stopOpacity=".85" /><stop offset=".25" stopColor="#cfe6ff" stopOpacity=".28" /><stop offset="1" stopColor="#cfe6ff" stopOpacity="0" /></radialGradient>
        <pattern id="sc-crowd" width="22" height="16" patternUnits="userSpaceOnUse"><g fill="#fff"><circle cx="4" cy="4" r="1.7" opacity=".34" /><circle cx="14" cy="6" r="1.7" opacity=".16" /><circle cx="9" cy="12" r="1.7" opacity=".22" /><circle cx="19" cy="13" r="1.7" opacity=".4" /></g></pattern>
      </defs>
      <rect width="1600" height="900" fill="url(#sc-sky)" />
      <path className="sc-roof" d="M0 250Q800 120 1600 250V300Q800 176 0 300z" />
      <path className="sc-stand" d="M0 300Q800 176 1600 300V520Q800 420 0 520z" /><path d="M0 300Q800 176 1600 300V520Q800 420 0 520z" fill="url(#sc-crowd)" />
      <path className="sc-stand2" d="M0 520Q800 420 1600 520V610Q800 540 0 610z" /><path d="M0 520Q800 420 1600 520V610Q800 540 0 610z" fill="url(#sc-crowd)" />
      <path d="M0 610Q800 540 1600 610V900H0z" fill="url(#sc-turf)" />
      <g fill="#fff" opacity=".05"><path d="M250 583L120 900H380L470 568z" /><path d="M680 557L640 900H960L920 557z" /><path d="M1130 568L1220 900H1480L1350 583z" /></g>
      <g fill="none" stroke="#fff" strokeOpacity=".3" strokeWidth="3"><path d="M800 556V900" /><ellipse cx="800" cy="735" rx="230" ry="66" /><path d="M0 640Q800 566 1600 640" /></g>
      {[150, 520, 1080, 1450].map((x) => <g key={x}><circle cx={x} cy={x < 300 || x > 1300 ? 205 : 160} r="210" fill="url(#sc-lamp)" /><rect x={x - 34} y={(x < 300 || x > 1300 ? 205 : 160) - 9} width="68" height="18" rx="4" fill="#f4faff" /></g>)}
    </svg>
  );
});

/** Stade d'un club : anneaux de tribunes selon la capacité réelle enregistrée dans la partie. */
export function Stadium({ name, club, capacity }: { name: string; club: string; capacity: number }) {
  const rings = capacity >= 60000 ? 4 : capacity >= 30000 ? 3 : capacity >= 10000 ? 2 : 1, roof = capacity >= 20000, h = hueOf(club);
  return (
    <figure className="stadium">
      <svg viewBox="0 0 400 230" role="img" aria-label={`Représentation de ${name}, ${capacity.toLocaleString("fr-FR")} places`}>
        <ellipse cx="200" cy="140" rx={122 + rings * 18} ry={62 + rings * 10} fill="rgba(0,0,0,.45)" />
        {Array.from({ length: rings }, (_, i) => rings - i).map((r) => <g key={r}><ellipse cx="200" cy={128 - r * 5} rx={108 + r * 17} ry={52 + r * 9} fill={`hsl(${h} ${r % 2 ? 62 : 48}% ${16 + r * 8}%)`} /><ellipse cx="200" cy={128 - r * 5} rx={104 + r * 17} ry={49 + r * 9} fill="none" stroke="#fff" strokeOpacity=".45" strokeWidth="2.4" strokeDasharray="1.5 5" /></g>)}
        {roof && <ellipse cx="200" cy={128 - rings * 5} rx={110 + rings * 17} ry={54 + rings * 9} fill="none" stroke="#e8f1f8" strokeWidth="5" strokeOpacity=".8" />}
        <ellipse cx="200" cy="128" rx="108" ry="52" fill="#0b2416" /><path d="M128 98H272L300 156H100z" fill="#24854a" />
        <g fill="none" stroke="#fff" strokeOpacity=".75" strokeWidth="1.6"><path d="M128 98H272L300 156H100zM200 98V156" /><ellipse cx="200" cy="126" rx="21" ry="9" /><path d="M121 112H146L139 142H107M279 112H254L261 142H293" /></g>
      </svg>
      <figcaption><b>{name}</b><span>{capacity.toLocaleString("fr-FR")} places</span></figcaption>
    </figure>
  );
}

/** Radar des six attributs. */
export function Radar({ labels, v }: { labels: readonly string[]; v: number[] }) {
  const n = labels.length, at = (i: number, r: number) => { const a = (Math.PI * 2 * i) / n - Math.PI / 2; return `${(130 + Math.cos(a) * r).toFixed(1)},${(112 + Math.sin(a) * r).toFixed(1)}`; };
  const ring = (r: number) => labels.map((_, i) => at(i, r)).join(" ");
  return (
    <svg className="radar" viewBox="0 0 260 224" role="img" aria-label={labels.map((l, i) => `${l} ${v[i]}`).join(", ")}>
      {[20, 40, 60, 80].map((r) => <polygon key={r} points={ring(r)} className="rd-ring" />)}
      {labels.map((l, i) => <polyline key={l} points={`130,112 ${at(i, 80)}`} className="rd-ring" />)}
      <polygon points={v.map((x, i) => at(i, x * 0.8)).join(" ")} className="rd-val" />
      {labels.map((l, i) => { const [x, y] = at(i, 97).split(","); return <text key={l} x={x} y={Number(y) + 4} textAnchor="middle">{l}</text>; })}
    </svg>
  );
}
