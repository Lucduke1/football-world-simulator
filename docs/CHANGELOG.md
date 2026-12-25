# Journal des versions

## 0.11.0 — 2026-12-25 — modes PRO et PLAYER, performances
- Deux identités graphiques sur les mêmes pages : jetons communs (`theme.css`, base et PRO), `player.css`, choix dans `mode.tsx`, dessins dans `art.tsx`. Préférence `fws.mode` hors des parties.
- Effectifs établis une fois par journée de matchs ; listes de clubs, marché et recherche calculés en un parcours. Résultat de simulation identique (empreinte de `cargo run --release -p fws-store --example bench`).
- Barrages : demandés seuls au noyau ; longs tableaux complétés au défilement ; recherche retardée de 180 ms.
- Corrigés : retour à la liste des clubs, « null » au premier tour de Coupe, barrages absents au-delà de 5 000 matchs.

## 0.10.0 — 2026-12-25 — multi-gestion, sélections, enquêtes, dettes
- Multi-gestion : plusieurs fonctions sur plusieurs entités (clubs, sélections, MFA) ; droits vérifiés par le moteur ; sélecteur d'entité active.
- « Ballon d'Or de Miréva » retiré (cérémonie, palmarès, messages, actualités, parties existantes comprises).
- Dossiers d'enquête : pièces à consulter, analyse automatique qui avertit sans décider, actes d'instruction, décisions et conséquences.
- Compétitions de sélections : qualifications, Euro, Ligue des Nations, Coupe du Monde, Copa América, CAN, amicaux ; rôle de sélectionneur.
- Dettes des clubs : créanciers, échéances, intérêts, retards, remboursement anticipé.
- Montants à l'euro : affichage et opérations enregistrées, sans centimes.
- Coupes d'Europe à 36 clubs chacune ; 52 clubs fictifs de 26 pays.
- Coupe de Miréva tour par tour avec tableau ; SuperCoupe en fin de saison.
- 20 dispositifs avec coordonnées, rôles et effets ; dispositif de l'IA selon entraîneur, philosophie et effectif.
- 17 profils de joueurs ; effectifs rééquilibrés ; postes secondaires.
- Historique de carrière par saison (schéma v5, table player_season) et fenêtre joueur accessible depuis tous les écrans.


## 0.4.0 — monde jouable (livraison globale)
- Simulation complète : 512 clubs (128 officiels importés + 384 générés, marqués), effectifs complétés à 25 par des joueurs générés marqués « GENP- ».
- Championnats aller-retour, coupe à 512 (1 021 matchs), barrages, fin de saison bloquée par la décision MFA.
- Moteur de match minute par minute (tirs, buts, passes décisives, cartons, blessures, remplacements, prolongation, tirs au but) avec revue 2D.
- Finances (billetterie, droits TV, salaires, primes, injections tracées), transferts et prêts IA, offres du joueur, sanctions MFA, édition EFL tracée.
- Actualités, historique des saisons, export JSON, sauvegardes automatiques après chaque avance.
- Interface : 13 pages jouables, contrôle du temps (+1 j, +1 sem., +1 mois, fin de saison, interruption).
## 0.3.0 — 2026-12-25 (développée et testée sous Linux ; non encore livrée sous Windows)

- Pyramide officielle de 512 clubs et règles du dossier (montées, descentes, barrages, classement comparatif) en données, crate `fws-rules`.
- Passage de saison : montées, descentes, barrages, placement des arrivants par tirage entre les places libres ;
  testé sur 74 saisons et 3 graines (effectifs constants, montées = descentes sur chaque liaison).
- Import : Excel, CSV, texte délimité, JSON ; détection des feuilles, de la ligne d'en-têtes, du séparateur et de l'encodage ;
  correspondance des colonnes proposée et modifiable ; rapport par ligne (erreurs, avertissements, doublons potentiels, champs vides).
- Écriture : une transaction ; point de restauration et copie du fichier source avant chaque import ; aucune valeur écrasée sans l'option dédiée ;
  un champ vide n'efface rien ; journal des imports et des modifications.
- Monde officiel : création refusée tant que les 128 clubs des divisions 1 à 4 ne sont pas complets et nommés.
- Schéma v3 : divisions, groupes (capacité garantie par la base), clubs, stades, joueurs, personnel, journal des imports.
- Écran « Import de données » ; pyramide affichée à l'accueil ; la liste des mondes montre leur nom.

## 0.2.0 — 2026-12-25 (développée et testée sous Linux ; non encore livrée sous Windows)

- Contrats d'interface figés : événements (clé d'idempotence, priorité, ordre déterministe), calendrier,
  règlements versionnés avec dates d'effet (MFA seule, sans chevauchement, non modifiables), corrections
  historiques (D-33 : MFA seule, raison obligatoire, ancienne valeur conservée, agrégats à recalculer).
- Schéma v2 (migration 0002), montée automatique des fichiers v1 sur copie vérifiée.
- Sauvegardes : instantanés vérifiés par empreinte SHA-256, points de restauration, sauvegardes automatiques
  (5 conservées, déclenchées par la progression du temps à partir de la V0.15), corbeille de 30 jours (D-23),
  bac à sable isolé qui ne peut jamais remplacer le monde principal.
- Une sauvegarde n'est jamais créée à partir d'un monde corrompu ; une sauvegarde corrompue est refusée au chargement.
- Écran « Sauvegardes » dans l'application ; les bacs à sable apparaissent dans la liste des mondes.
- Journal : horodatage ISO 8601 lisible.
- Test de coupure réelle : processus tué en pleine écriture, cinq fois.
- Interface : Vite 8 et plugin React 6 ; `npm audit` : 0 vulnérabilité.
- Corrigé : après une purge, une nouvelle sauvegarde automatique créée dans la même seconde pouvait
  réutiliser l'identifiant d'une sauvegarde supprimée et être effacée aussitôt.

## 0.1.0 — 2026-12-25 (développée, testée sous Linux ; non encore livrée sous Windows)

- Socle : dates de monde (jour 0 = 2027-07-01), monnaie en centimes d'euro, provenance des mondes.
- Générateur pseudo-aléatoire reproductible à flux nommés, valeurs de référence figées.
- Persistance SQLite (WAL, un écrivain), migration v1, migrations sur copie vérifiée, refus des pertes.
- Journal des actions et flux d'événements en ajout seul, idempotent.
- Banc d'essai `fws` (rng-check, new-world, info, rename, log, migrate, check).
- Application Tauri 2 : fenêtre, icône, configuration de l'installateur NSIS, permissions minimales, journal technique.
- Interface : thème sombre, barre latérale, barre supérieure (monde, date, rôle), accueil fonctionnel, paramètres ;
  les autres pages annoncent la version qui les remplira.

## 0.5.0
- Correction majeure : économie déséquilibrée (tous les clubs à environ −150 M€ après une saison). Barème des salaires revu (PROVISOIRE) ; test « économie soutenable » par niveau.
- Dispositifs tactiques pour vos clubs : 4-4-2, 4-3-3, 4-2-3-1, 3-5-2, 5-3-2, 4-5-1.
- Contrats : prolongation (refus sous 90 % du salaire demandé) et libération (indemnité provisoire de 26 semaines).
- Records : meilleurs buteurs de l'histoire, palmarès des clubs, Hall of Fame (critère provisoire : 150 buts ou 500 matchs).
- Le bandeau du compte rendu disparaît au changement de page.

## 0.6.0 — refonte visuelle
- Thème « Nuit de stade » : fond sombre violet, accents néon, cartes translucides, typographie renforcée.
- Barre latérale compacte avec icônes vectorielles ; logo FWS ; contrôle du temps en pilule.
- Accueil : bandeau du club principal et tuiles de vos clubs.
- Écussons générés (initiales + couleur stable) dans les classements et la liste des clubs ; aucun logo réel.
- Fiche joueur façon carte : note, poste, puces, statistiques en tuiles, attributs colorés.
- Fiche club : onze probable sur le terrain selon le dispositif, tuiles « En bref », libellés financiers en français.

## 0.7.0
- Classements : icônes ▲ montée, ⚔ barrage, ▼ descente (projection d'après le classement, ou propositions en fin de saison).
- MFA : choix précis des montées et descentes (remplacer un club par un autre du même groupe), licences (un club sans licence ne peut pas monter), reports de match, rachats, fusions (club refondé généré à la place du club absorbé), création de club à la place d'un club généré, quotas européens enregistrés (appliqués quand les compétitions européennes existeront), dossiers d'enquête avec clôture et sanction.
- Président : club actif au choix dans la barre du haut, « Prendre le contrôle de ce club » sur toute fiche club, bouton « Prochain match ».
- Joueur : « Incarner ce joueur » sur la fiche, bouton « Prochain match » sur son club.
- GEN des joueurs générés par niveau, décision utilisateur : 2e 57–72, 3e 52–67, 4e 47–62, 5e 42–57, 6e 37–52, 7e 32–47, 8e 27–42, 9e 22–37 (1re : 62–77, provisoire). Test de répartition.

## 0.8.0
- Coupes d'Europe (Ligue des Champions 24 clubs, Europa League 24, Conférence League 16 max) : phase de ligue à 8 journées (tirage en 4 pots, pas d'adversaire du même pays), barrages, huitièmes/quarts/demies aller-retour, finale sur match unique. Participants 2027 fixés par l'utilisateur ; ensuite 1er–2e / 3e–5e / 6e de King's League.
- Base mondiale : 59 clubs étrangers et 1 298 joueurs (data/world/world.json), attributs générés quand non fournis (marqués « généré »).
- Centres de formation (D-38 à D-42) : U19/U17, 10 joueurs par équipe, 3 à 6 arrivées par an, promotion par le président, investissement, matchs « artificiels » (statistiques seules).
- Pages Europe et Académie ; import : nouveaux synonymes (ID joueur, entraîneurs, personnel), feuilles Contrats/Finances/Droits TV ignorées.

## V0.9 — Finalisation et enrichissement
- Finances président (solde, budget, masse salariale, recettes/dépenses par catégorie, historique), onglet Formation (terrain visuel, compositions sauvegardées, capitaine/tireurs, malus hors poste), valeurs et salaires recalibrés par niveau, lanceur (Nouvelle partie / Continuer / Charger une base / Options), marché et fenêtre de négociation (club contre club, puis contrat joueur), messagerie par rôle avec actions, cérémonie de fin de saison (MFA), rôles directeur sportif et entraîneur.
- Décisions : D-46 modèle de valeur (GEN, âge, poste, forme, contrat, notoriété, niveau) ; D-47 primes de victoire ; D-48 coefficient de poste ; solde initial = 16 mois de droits TV.
