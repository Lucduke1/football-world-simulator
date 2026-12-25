// Icônes vectorielles maison (trait 1.8, 24×24).
const P: Record<string, string> = {
  accueil: "M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z",
  calendrier: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
  championnats: "M5 20V10M12 20V4M19 20v-7",
  competitions: "M7 4h10v4a5 5 0 0 1-10 0zM7 6H4a3 3 0 0 0 3 4M17 6h3a3 3 0 0 1-3 4M12 13v4M8 21h8M9 17h6",
  clubs: "M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z",
  joueurs: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 3.6-6 8-6s8 2 8 6",
  entraineurs: "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20c0-3.5 3-5.5 6.5-5.5S15.5 16.5 15.5 20M16 4.5a3.5 3.5 0 0 1 0 6.5M18 14.8c2 .6 3.5 2.4 3.5 5.2",
  transferts: "M4 8h14l-4-4M20 16H6l4 4",
  finances: "M3 7h18v12H3zM3 11h18M7 15h3",
  actualites: "M5 4h12v16H6a2 2 0 0 1-2-2V6M17 8h3v10a2 2 0 0 1-2 2M8 8h6M8 12h6M8 16h4",
  historique: "M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5M12 7v5l3 2",
  mfa: "M12 3v18M5 7h14M5 7l-3 7a3 3 0 0 0 6 0zM19 7l-3 7a3 3 0 0 0 6 0zM8 21h8",
  editeurs: "M4 20h4L19 9l-4-4L4 16zM13.5 6.5l4 4",
  selections: "M5 21V4M5 4h11l-2 4 2 4H5",
  fonctions: "M4 8h16v12H4zM9 8V5h6v3M4 13h16M12 12v3",
  enquetes: "M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM15 15l6 6M7 10h6M10 7v6",
  messages: "M3 6h18v12H3zM3 7l9 7 9-7",
  formation: "M3 5h18v14H3zM12 5v14M3 12h4M17 12h4M9 12a3 3 0 1 0 6 0 3 3 0 0 0-6 0",
  europe: "M12 3l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.3 6.8 19.1l1-5.8L3.5 9.2l5.9-.9z",
  academie: "M12 4l10 5-10 5L2 9zM6 12v5c0 1.5 2.7 3 6 3s6-1.5 6-3v-5",
  import: "M12 15V3M7 8l5-5 5 5M4 15v5h16v-5",
  sauvegardes: "M5 3h11l3 3v15H5zM8 3v6h8V3M8 21v-7h8v7",
  parametres: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-2.9-1.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1A1.7 1.7 0 0 0 3 15H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.2-2.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1A1.7 1.7 0 0 0 10 3.1V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 2.9 1.2l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0 1.2 2.9H21a2 2 0 1 1 0 4h-.1z",
};
export function Icon({ name, size = 20 }: { name: string; size?: number }) {
  return <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden><path d={P[name] ?? P.accueil} /></svg>;
}
