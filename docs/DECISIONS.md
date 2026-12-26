# Décisions

Registre complet des 34 décisions : audit de conception, section « Registre des décisions ».

## Décisions de l'utilisateur (2026-12-25)

| ID | Décision |
| --- | --- |
| D-01 | Positions 2D régénérées depuis la graine ; seuls les événements notables et les statistiques sont stockés |
| D-09 | GEN calculé depuis les attributs avec pondération par poste ; une édition EFL réajuste les attributs et marque le joueur « édité » |
| D-19 | Monnaie : euro, stocké en centimes entiers |
| D-21 | Fortune des propriétaires illimitée mais chaque injection tracée ; indicateur d'équilibre |
| D-23 | Corbeille de 30 jours pour l'état quitté lors d'un chargement de point de restauration |
| D-32 | Archives : tout est conservé, sans limite de durée ni réduction de détail |
| D-33 | Corrections historiques : MFA seule, tracées (ancienne valeur visible, raison obligatoire), recalcul des agrégats concernés |
| D-03 | Montées et descentes : dossier de transmission, section 3 (voir AMENDEMENTS.md) |
| D-04 | Barrages : dossier, section 4 |
| D-06 | Départage coupe et barrages : prolongation puis tirs au but, sans buts à l'extérieur |
| D-35 | Pyramide à 512 clubs (remplace le §12) |
| D-36 | Coupe nationale ouverte aux 512 clubs : 8 tours aller-retour + finale, 1 021 matchs |
| D-37 | Placement après montées et descentes : places libres, par tirage reproductible |
| D-28 (révisée) | Données officielles exigées pour les divisions 1 à 4, soit 128 clubs |
| D-07 | Sans objet depuis la pyramide à 512 clubs |
| D-31 | PC de référence : Ryzen 5 7600X, 32 Go DDR5 6000, SSD NVMe ; budgets à fixer après mesures |

Ouvertes : D-02, D-05, D-08, D-10 à D-18, D-20, D-22, D-24 à D-27, D-29, D-30, D-34.

## Décisions techniques locales (réversibles, documentées)

| Date | Décision | Raison |
| --- | --- | --- |
| 2026-12-25 | Générateur : FNV-1a 64 + SplitMix64 + xoshiro256**, écrits dans le projet, sans dépendance | Aucune mise à jour de bibliothèque ne peut changer les résultats (§118) |
| 2026-12-25 | Premier gel des valeurs de référence du générateur (`frozen_reference_values`) | Détecter tout changement d'algorithme ; ne jamais les modifier pour faire passer un test |
| 2026-12-25 | Migration sur copie vérifiée ; l'original est conservé en `.avant-migration-vN` | §120 |
| 2026-12-25 | Un retour de schéma qui ferait perdre des données est refusé | §100 : pas de perte silencieuse |
| 2026-12-25 | Le monde officiel n'est pas créable avant l'import validé (V0.3) | §8, §121 |
| 2026-12-25 | `fws-app` exclu des `default-members` Cargo | Les tests du noyau tournent partout sans dépendances graphiques |
| 2026-12-25 | Installateur NSIS par utilisateur, WebView2 embarqué en amorçage | Installation sans droits administrateur |
| 2026-12-25 | 5 sauvegardes automatiques conservées | Le cahier n'en fixe pas le nombre ; réglable plus tard |
| 2026-12-25 | Sauvegardes dans `<monde>.saves/{auto,restore,trash}`, une copie SQLite + un manifeste JSON avec SHA-256 | Vérification d'intégrité sans ouvrir le monde (§120) |
| 2026-12-25 | La corbeille est purgée à l'ouverture d'un monde, sur l'horloge réelle | D-23 ; le moteur n'utilise jamais l'horloge réelle |
| 2026-12-25 | Charger une sauvegarde d'une autre provenance (ex. bac à sable vers monde principal) est refusé | §98 |
| 2026-12-25 | Priorité par défaut des événements : 100 ; les valeurs par type seront fixées avec leurs modules | §119 |
| 2026-12-25 | Vite 8 et @vitejs/plugin-react 6 | Corrige les vulnérabilités signalées par `npm audit` (outils de développement uniquement) |
| 2026-12-25 | Classement comparatif entre groupes : ratios comparés par produits croisés d'entiers | Aucun arrondi ; dossier, section 4 |
| 2026-12-25 | GEN, potentiel et attributs importés conservés en texte, non interprétés | D-09 et D-10 non encore tranchées ; rien n'est inventé |
| 2026-12-25 | Une erreur bloque tout l'import ; un avertissement ne le bloque pas | §121 : validation avant intégration |
| 2026-12-25 | Changement de division ou de groupe d'un club existant jamais fait par un import | Décision de la MFA (§14) |
| 2026-12-25 | L'interface envoie le contenu du fichier au noyau ; aucun accès disque donné à l'interface | §125 : permissions minimales |
| 2026-12-25 | Pyramide inscrite dans chaque nouveau monde (règlement `pyramid/mireva` v1) | §435 : règlement daté |

## V0.8 (provisoire, à valider)
- D-43 : format européen « réel » (phase de ligue à 36 simplifiée à 24 clubs, 8 journées) adapté aux clubs fournis.
- D-44 : primes européennes fictives de type UEFA (params::EURO_PRIZE).
- D-45 : GEN des clubs étrangers : fournis si présents, sinon générés.

## V0.10 (demandes de l'utilisateur du 2026-12-25 ; hypothèses à valider)
- D-46 : une dette à 0 dans le classeur est lue comme « non renseignée » : le jeu en estime une. Seul Impérial a un montant (1,3 milliard d'euros).
- D-47 : Miréva est traitée comme une sélection européenne.
- D-48 : cycle international provisoire de quatre ans : Euro la première saison, Ligue des Nations, Coupe du Monde la troisième, Ligue des Nations.
- D-49 : sans mandat à la MFA, l'institution valide seule montées et descentes.
- D-50 : sur une nouvelle partie, le troisième avant-centre d'un effectif devient ailier, GEN conservé ; les parties existantes ne sont pas modifiées.
- D-51 : les clubs fictifs reçoivent des places réservées en Ligue des Champions et en Europa League (voie des champions).
- D-52 : SuperCoupe après la dernière compétition de clubs ; en cas de doublé, le champion affronte le finaliste de la Coupe.

## V0.12 (2026-12-26 ; hypothèses à valider)
- D-53 : le texte de l'utilisateur prime (effectifs exacts de ses 5 clubs), puis son fichier Osiris Saison 1 (6 clubs), puis le fichier Mireva (9 autres clubs de King's League).
- D-54 : John Stones, Christian Mawissa, Antony, Yarek, Arthur Vermeeren, Josko Gvardiol, Reece James et Rayan Cherki n'avaient ni date de naissance ni nationalité : ajoutées de mémoire. Celles de Victor Chanteclerc et d'autres joueurs non renseignés restent vides ou estimées (25 ans).
- D-55 : contrats déjà expirés dans les fichiers : durée tirée par le jeu.
- D-56 : joueurs générés : -2 ou -3 de GEN, y compris dans les centres de formation.
- D-57 : barèmes provisoires des écarts de niveau, primes de signature, remboursement renforcé, SuperCoupe de l'UEFA et classement du Ballon d'Or mondial (attribué automatiquement).
- D-58 : « 85+ très rares parmi les agents libres » : leur contrat est presque toujours prolongé et les clubs de l'élite les recrutent.

## V0.13 (2026-12-26)
- Demande de l'utilisateur : Axel Sombret (77/86) et Assan Ouédraogo (78/87) à Immortal ; suspension de 3 matchs au maximum ; contrats d'au moins deux ans hors championnat de Miréva ; recrutement par les clubs européens.
- D-59 (à valider) : « hors championnat mirévien » = les clubs étrangers ; -3 de GEN à leurs joueurs ; blessures 0,0010 par minute, 3 à 26 jours.

- Prochain match : choix entre simuler et regarder en 2D, avec réglage de la composition avant le coup d'envoi (V0.13). La 2D rejoue le match calculé : pas de changement de tactique en cours de match.
