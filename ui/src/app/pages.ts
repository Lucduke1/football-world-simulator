// Pages minimales du §88. Chaque page indique honnêtement la version qui la remplira (§111).
export interface PageDef { id: string; label: string; icon: string; arrives?: string; scope?: string }

export const PAGES: PageDef[] = [
  { id: "accueil", label: "Accueil", icon: "⌂" },
  { id: "sauvegardes", label: "Sauvegardes", icon: "⟲" },
  { id: "import", label: "Import de données", icon: "⇪" },
  { id: "calendrier", label: "Calendrier", icon: "▦", arrives: "V0.12", scope: "Vues journée, semaine, mois et saison ; trêves, fenêtres de transferts, échéances." },
  { id: "championnats", label: "Championnats", icon: "≡", arrives: "V0.11", scope: "Les neuf divisions de Miréva, classements et groupes." },
  { id: "clubs", label: "Clubs", icon: "◈", arrives: "V0.5", scope: "Fiches des 256 clubs, stades, infrastructures, identité et chronologie." },
  { id: "joueurs", label: "Joueurs", icon: "●", arrives: "V0.7", scope: "Fiches joueurs, GEN, potentiel, attributs, contrats." },
  { id: "entraineurs", label: "Entraîneurs", icon: "◐", arrives: "V0.10", scope: "Entraîneurs et personnel, philosophies, carrières." },
  { id: "transferts", label: "Transferts", icon: "⇄", arrives: "V0.18", scope: "Marché, négociations, prêts, rumeurs, historique." },
  { id: "competitions", label: "Compétitions", icon: "◆", arrives: "V0.11", scope: "Coupes, supercoupes, barrages, compétitions européennes." },
  { id: "selections", label: "Équipes nationales", icon: "⚑", arrives: "V0.24", scope: "Sélections, Coupe du monde, Euro, Ligue des nations." },
  { id: "finances", label: "Finances", icon: "€", arrives: "V0.17", scope: "Journal comptable, revenus, salaires, billetterie, sponsors." },
  { id: "actualites", label: "Actualités", icon: "✉", arrives: "V0.26", scope: "Flux généré à partir des événements réels du monde." },
  { id: "historique", label: "Historique", icon: "⌛", arrives: "V0.25", scope: "Saisons archivées, records, Hall of Fame, encyclopédie." },
  { id: "mfa", label: "MFA", icon: "⚖", arrives: "V0.21", scope: "Centre de contrôle : demandes, infractions, sanctions, licences." },
  { id: "editeurs", label: "Éditeurs", icon: "✎", arrives: "V0.7", scope: "Éditeur EFL des joueurs, modifications groupées et journalisées." },
  { id: "parametres", label: "Paramètres", icon: "⚙" },
];
