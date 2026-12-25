// Pages du §88. Celles qui ne sont pas encore développées l'indiquent (§111).
export type Section = "club" | "comp" | "monde" | "inst" | "sys";
export const SECTIONS: [Section, string][] = [["club", "Ma carrière"], ["comp", "Compétitions"], ["monde", "Monde"], ["inst", "Institutions"], ["sys", "Système"]];
export interface PageDef { id: string; section: Section; label: string; icon: string; arrives?: string; scope?: string }

export const PAGES: PageDef[] = [
  { id: "accueil", section: "club", label: "Accueil", icon: "⌂" },
  { id: "fonctions", section: "club", label: "Mes fonctions", icon: "◉" },
  { id: "calendrier", section: "comp", label: "Calendrier", icon: "▦" },
  { id: "championnats", section: "comp", label: "Ligues", icon: "≡" },
  { id: "competitions", section: "comp", label: "Coupes", icon: "◆" },
  { id: "messages", section: "club", label: "Messages", icon: "✉" },
  { id: "formation", section: "club", label: "Formation", icon: "▤" },
  { id: "europe", section: "comp", label: "Europe", icon: "★" },
  { id: "selections", section: "comp", label: "Sélections", icon: "⚑" },
  { id: "academie", section: "club", label: "Académie", icon: "✚" },
  { id: "clubs", section: "monde", label: "Clubs", icon: "◈" },
  { id: "joueurs", section: "monde", label: "Joueurs", icon: "●" },
  { id: "entraineurs", section: "monde", label: "Entraîneurs", icon: "◐" },
  { id: "transferts", section: "monde", label: "Transferts", icon: "⇄" },
  { id: "finances", section: "club", label: "Finances", icon: "€" },
  { id: "actualites", section: "monde", label: "Actualités", icon: "✉" },
  { id: "historique", section: "comp", label: "Historique", icon: "⌛" },
  { id: "mfa", section: "inst", label: "MFA", icon: "⚖" },
  { id: "enquetes", section: "inst", label: "Enquêtes", icon: "⌕" },
  { id: "editeurs", section: "inst", label: "Éditeurs", icon: "✎" },
  { id: "import", section: "sys", label: "Import", icon: "⇪" },
  { id: "sauvegardes", section: "sys", label: "Sauvegardes", icon: "⟲" },
  { id: "parametres", section: "sys", label: "Paramètres", icon: "⚙" },
];
