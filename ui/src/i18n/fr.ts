// Langue initiale : français (§94). Les autres langues ajouteront un fichier de même forme.
export const fr = {
  roles: {
    mfa: "Directeur de la MFA",
    president: "Président de club",
    sporting_director: "Directeur sportif",
    coach: "Entraîneur",
    national_coach: "Sélectionneur",
    efl_manager: "EFL Manager",
    player: "Joueur",
    observer: "Observateur",
  },
  provenance: { official: "Officiel", synthetic: "Développement (données synthétiques)", sandbox: "Bac à sable" },
} as const;

export type Role = keyof typeof fr.roles;
