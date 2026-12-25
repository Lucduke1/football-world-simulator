// Pages du §88. Celles qui ne sont pas encore développées l'indiquent (§111).
export interface PageDef { id: string; label: string; icon: string; arrives?: string; scope?: string }

export const PAGES: PageDef[] = [
  { id: "accueil", label: "Accueil", icon: "⌂" },
  { id: "fonctions", label: "Mes fonctions", icon: "◉" },
  { id: "calendrier", label: "Calendrier", icon: "▦" },
  { id: "championnats", label: "Ligues", icon: "≡" },
  { id: "competitions", label: "Coupes", icon: "◆" },
  { id: "messages", label: "Messages", icon: "✉" },
  { id: "formation", label: "Formation", icon: "▤" },
  { id: "europe", label: "Europe", icon: "★" },
  { id: "selections", label: "Sélections", icon: "⚑" },
  { id: "academie", label: "Académie", icon: "✚" },
  { id: "clubs", label: "Clubs", icon: "◈" },
  { id: "joueurs", label: "Joueurs", icon: "●" },
  { id: "entraineurs", label: "Entraîneurs", icon: "◐" },
  { id: "transferts", label: "Transferts", icon: "⇄" },
  { id: "finances", label: "Finances", icon: "€" },
  { id: "actualites", label: "Actualités", icon: "✉" },
  { id: "historique", label: "Historique", icon: "⌛" },
  { id: "mfa", label: "MFA", icon: "⚖" },
  { id: "enquetes", label: "Enquêtes", icon: "⌕" },
  { id: "editeurs", label: "Éditeurs", icon: "✎" },
  { id: "import", label: "Import", icon: "⇪" },
  { id: "sauvegardes", label: "Sauvegardes", icon: "⟲" },
  { id: "parametres", label: "Paramètres", icon: "⚙" },
];
