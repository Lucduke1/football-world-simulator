# Problèmes connus

| Date | Problème | Effet | Suite |
| --- | --- | --- | --- |
| 2026-12-25 | Installateur, lancement hors ligne et désinstallation non testés sous Windows | Non vérifié | À faire sur le PC de référence |
| 2026-12-25 | Captures 1280×720, 2560×1440, 3840×2160 non faites | Non vérifié | À faire si l'écran le permet, sinon noté « non testé » |
| 2026-12-25 | La coupure pendant une migration est simulée dans le processus | Seule la coupure pendant l'écriture est testée réellement | Test par processus tué pendant une migration en V0.3 |
| 2026-12-25 | Le rôle choisi dans la barre supérieure n'est pas mémorisé | Retour à « Observateur » au redémarrage | Profils et rôle persistant en V0.22 |
| 2026-12-25 | Le transfert de fichiers vers le PC a modifié les 3 icônes PNG | Restaurées avec `git restore` | Livraisons suivantes par bundle Git uniquement |
| 2026-12-25 | Le dossier annonce 30 groupes, son tableau en donne 31 | Le logiciel suit le tableau (31) | Confirmation de l'utilisateur attendue (AMENDEMENTS.md) |
| 2026-12-25 | Une cellule de fichier texte sur plusieurs lignes n'est pas prise en charge | Rare dans les exports Excel | À traiter si un fichier réel le demande |
| 2026-12-25 | Le départage à l'intérieur d'un groupe (D-02) n'est pas défini | Le passage de saison reçoit des classements déjà établis | À trancher avant V0.11 |

## V0.4
- Paramètres économiques et de progression PROVISOIRES (crates/fws-sim/src/params.rs), à valider.
- Départage en groupe provisoire (D-02 ouverte). Dossier : « 30 groupes » contre 31 dans le tableau (le code suit le tableau).
- 5 407 joueurs du fichier sans club de Miréva : non placés.
- État de simulation stocké en JSON (sim_state) : dette technique, à normaliser.
- Tactique fixe 4-4-2 ; pas de clauses, primes, agents, rumeurs ; pas de compétitions européennes, internationales ni jeunes.
- Le bandeau du dernier compte rendu reste affiché jusqu'à la prochaine avance.

## V0.5
- Les mondes simulés avant la 0.5 gardent les anciens salaires : recréer le monde officiel.
- Gardiens sous-notés (GEN 50–55) : la formule GEN (D-09, provisoire) applique les 6 attributs de champ aux gardiens.

## V0.8
- Primes européennes, coût et effet de l'investissement en centre de formation : valeurs PROVISOIRES (params.rs), à valider.
- Si le vivier de clubs étrangers est insuffisant, la Conférence League compte 8 clubs au lieu de 16 (tours directs, sans barrages).
- Clubs étrangers : attributs et nationalités estimés (colonne « Remarques » du fichier) ; non officiel.
- Pages Europe/Académie : compilées et typées, mais non vérifiées par capture dans l'application réelle.
- Les feuilles Contrats, Finances, Droits TV et tactiques d'entraîneurs du fichier Osiris ne sont pas encore lues par le jeu.

## V0.9 — limites connues
- Vérification dans l'application réelle faite avant les derniers correctifs ; non revérifiés visuellement : signature complète, actions de la messagerie, panneau des récompenses, suppression depuis le lanceur.
- Droits par rôle appliqués côté serveur uniquement sur les nouvelles commandes (négociations, compositions, récompenses) ; anciennes commandes restreintes par l'interface.
- Pas de tests automatiques dédiés pour compositions sauvegardées, malus hors poste, droits par rôle, persistance des messages/négociations.
- Audit complet du cahier des charges (point 8) non terminé.
- Primes de performance comptées dans l'offre du joueur mais pas versées ; prime de signature versée à la signature.

## V0.10 — limites connues
- Une partie dont la saison est entamée garde ses coupes d'Europe à 24/24/16 clubs ; les 36 clubs et les compétitions de sélections commencent la saison suivante.
- Les saisons jouées avant la V0.10 ne figurent pas dans l'historique des joueurs : elles n'avaient pas été enregistrées.
- Portraits des joueurs : illustrations générées, aucune photo n'est fournie.
- L'analyse des dossiers est un système de règles interne au jeu, sans service d'intelligence artificielle externe.
- Formats, calendriers, coefficients et niveaux des sélections et des clubs fictifs : provisoires.
- Un sélectionneur ne peut pas modifier sa liste pendant un rassemblement.

## V0.11 — limites connues
- Taille des parties : environ 70 Mo par saison, surtout le détail des matchs ; chaque avance recopie le fichier pour le point automatique. Format inchangé dans cette version.
- Les couleurs du mode PLAYER et les écussons viennent du nom du club, pas du champ « Couleurs ».

## V0.12 — limites connues
- L'import d'un classeur ne lit toujours pas les feuilles Finances et Contrats : budgets, dettes, contrats et salaires viennent de la base intégrée.
- Coupe de Miréva : les écarts entre divisions donnent souvent de larges scores (12 au maximum).
- Un club étranger à l'effectif décimé peut faire moins de cinq changements.
- Une composition enregistrée par le joueur n'est pas modifiée par la rotation.
- Les championnats étrangers ne sont pas simulés : le Ballon d'Or compare les statistiques par match.

## V0.13 — limites connues
- Les clubs étrangers n'ont pas de revenus simulés : leur budget de recrutement est renouvelé à un minimum chaque saison.
- Ils ne recrutent spontanément que dans les clubs de Miréva gérés par l'IA ; pour vos clubs, ils font des offres que vous pouvez refuser.
