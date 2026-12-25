# CAHIER DES CHARGES ET PROMPT MAÎTRE EXHAUSTIF
# FOOTBALL WORLD SIMULATOR
### Version 1.1 | Spécifications fonctionnelles, techniques et règles de simulation

---

## INSTRUCTION DE LECTURE ET DE MISSION

Ce document est le cahier des charges permanent, pas une demande de réaliser toutes les fonctionnalités en une seule intervention. Pour cette première intervention, effectuer uniquement l’audit et la conception demandés aux parties XXI et XXIII. Ne pas commencer le code avant validation. Les règles métier explicites priment sur les exemples et recommandations techniques. En cas de contradiction restante, demander une décision plutôt que choisir silencieusement.

---

# PARTIE I : IDENTITÉ ET OBJECTIF DU PROJET

## 1. Présentation générale

Tu es chargé de concevoir et de développer un jeu de simulation footballistique et de gestion extrêmement complet, dans lequel le joueur peut contrôler différentes organisations, gérer des clubs, suivre des carrières individuelles et observer l'évolution d'un univers footballistique entier pendant plusieurs décennies.

Le projet doit associer :

- La profondeur de gestion de Football Manager.
- Les systèmes de joueurs et les représentations visuelles inspirés des jeux EA Sports FC.
- Une simulation indépendante et autonome du monde du football.
- Une dimension historique permettant de conserver les événements, les performances et les records sur plusieurs générations.
- Une grande liberté de gestion grâce à différents rôles et éditeurs.
- Une immersion construite autour des médias, des supporters, des institutions et des événements du football.

Le jeu ne doit pas être une simple interface de gestion avec des résultats générés aléatoirement. Il doit posséder un véritable moteur de simulation, des règles cohérentes et des conséquences durables.

**Le monde doit continuer à vivre même lorsque le joueur n'intervient pas dans les décisions des clubs.**

## 2. Nature du projet

Le projet doit être développé entièrement de zéro.

Il ne faut pas modifier une ancienne base de données, un ancien site ou une ancienne application.

Les données initiales seront fournies progressivement par l'utilisateur.

Le nom définitif du logiciel pourra être choisi ultérieurement.

Le projet doit être conçu pour être évolutif, afin que de nouveaux systèmes, compétitions, règles et fonctionnalités puissent être ajoutés sans devoir reconstruire toute l'application.

## 3. Objectifs prioritaires

Respecter cet ordre de priorité :

1. Cohérence des données.
2. Fonctionnement réel de toutes les fonctionnalités.
3. Profondeur et qualité de la simulation.
4. Conservation de l'historique.
5. Performances.
6. Immersion.
7. Qualité visuelle.
8. Facilité d'utilisation.

Une interface magnifique ne compense jamais un moteur de simulation incohérent.

---

# PARTIE II : PLATEFORME ET ARCHITECTURE TECHNIQUE

## 4. Plateforme

Le logiciel doit être une application de bureau installable sur Windows.

Il ne doit pas nécessiter l'ouverture manuelle d'un navigateur.

L'application doit posséder :
- Une fenêtre indépendante.
- Une icône.
- Un installateur.
- Un dossier de données clairement identifié.
- Un système de sauvegarde local.
- Un système de mise à jour du logiciel qui préserve les sauvegardes.

L'application doit fonctionner entièrement hors ligne après son installation.

## 5. Technologies

Architecture recommandée :

- Tauri pour l'application Windows.
- React pour l'interface.
- TypeScript pour la structure du code.
- SQLite pour les données persistantes.
- Rust ou un moteur local adapté pour les calculs intensifs.
- Une architecture séparant complètement l'interface, les règles métier et les données.

Ces technologies sont des recommandations. Une modification est autorisée si elle améliore réellement la fiabilité, les performances ou la maintenabilité.

Toute modification importante de l'architecture doit être justifiée.

## 6. Architecture modulaire

Le logiciel doit être divisé en modules indépendants :

1. Application et navigation.
2. Gestion du monde.
3. Pays.
4. Divisions.
5. Clubs.
6. Joueurs.
7. Entraîneurs et personnel.
8. Compétitions.
9. Calendrier.
10. Simulation des matchs.
11. Transferts.
12. Finances.
13. Infrastructures.
14. Supporters.
15. MFA.
16. Équipes nationales.
17. Médias.
18. Carrières individuelles.
19. Historique.
20. Récompenses.
21. Sauvegardes.
22. Paramètres.
23. Éditeurs.
24. Tests et diagnostic.

Chaque module doit avoir des responsabilités clairement définies.

Ne pas créer un fichier unique contenant l'intégralité du jeu.

Ne pas mélanger les données de l'interface avec les données de simulation.

Les modifications de l'interface ne doivent pas pouvoir altérer accidentellement les règles du moteur.

## 7. Stockage et performances

Les données doivent être enregistrées localement.

La base de données doit permettre de conserver plusieurs décennies d'informations.

Prévoir :
- Des index adaptés.
- Des opérations de lecture et d'écriture optimisées.
- Des traitements par lots.
- Une simulation progressive.
- Des chargements à la demande.
- Une pagination pour les longues listes.
- Une gestion efficace des historiques.
- Des vérifications d'intégrité.

Les données historiques ne doivent jamais être supprimées simplement pour améliorer les performances.

Si les performances deviennent insuffisantes, demander l'autorisation de l'utilisateur avant toute réduction de profondeur de simulation.

---

# PARTIE III : UNIVERS ET CALENDRIER

## 8. Début de l'univers

Le monde commence le **1er juillet 2027**.

La première période simulée correspond à la préparation de la saison 2027/2028.

L'utilisateur pourra fournir les données de départ :
- Clubs.
- Effectifs.
- Joueurs.
- Entraîneurs.
- Divisions.
- Compétitions.
- Palmarès.
- Finances.
- Stades.
- Autres informations historiques.

Le monde officiel doit être entièrement initialisé et validé avant sa première simulation. Les mondes de test peuvent être initialisés séparément avec des données synthétiques.

## 9. Durée

Le monde doit être simulable jusqu'à la saison 2100/2101 dans un premier objectif.

Il doit ensuite pouvoir continuer au-delà de cette période.

Aucune limite artificielle de durée ne doit être intégrée dans l'architecture.

Les joueurs, clubs, entraîneurs, compétitions et institutions doivent pouvoir évoluer pendant plusieurs générations.

## 10. Temps

Le temps est contrôlé manuellement.

L'utilisateur choisit une date future et lance la simulation.

Tous les événements intermédiaires sont alors traités.

Le monde ne progresse pas lorsque l'utilisateur ferme le jeu.

Le temps peut être interrompu à tout moment.

Le joueur peut configurer les événements qui doivent provoquer un arrêt automatique.

Exemples :
- Offre importante reçue.
- Décision de la MFA.
- Blessure grave.
- Demande administrative.
- Événement concernant un club dirigé.
- Proposition de contrat.
- Événement majeur dans une compétition.

Une décision obligatoire en attente bloque la progression au-delà de l’événement concerné, quel que soit le rôle actif. Afficher la décision et permettre de rejoindre le rôle habilité à la traiter sans perdre l’état de simulation. Les décisions facultatives ne bloquent pas le temps.

Il n'existe pas de fonction spéciale permettant d'avancer directement jusqu'au prochain événement important.

Une commande de progression peut couvrir au maximum une saison de jeu. Elle s’arrête plus tôt à la date cible, à une interruption manuelle ou à une décision obligatoire. La définition exacte de la frontière de saison doit être validée avant implémentation.

## 11. Calendrier

Créer un calendrier avec plusieurs vues :

- Journée.
- Semaine.
- Mois.
- Saison.

Le calendrier doit présenter :
- Matchs.
- Entraînements.
- Compétitions.
- Fenêtres de transferts.
- Réunions.
- Conférences.
- Trêves internationales.
- Événements institutionnels.
- Échéances contractuelles.

Les horaires des matchs sont générés automatiquement en tenant compte des calendriers et des contraintes des compétitions.

Les matchs peuvent être reportés uniquement par décision de la MFA.

Un club peut déposer une demande de report, mais la MFA doit accepter ou refuser cette demande et définir la nouvelle date.

Les terrains neutres sont autorisés uniquement dans des circonstances exceptionnelles validées par la MFA.

---

# PARTIE IV : GÉOGRAPHIE FOOTBALLISTIQUE

## 12. Miréva

Miréva est le seul pays dont le football national est entièrement simulé.

Il possède une pyramide de neuf divisions.

### Structure officielle

| Niveau | Division | Clubs | Groupes |
|---:|---|---:|---:|
| 1 | King's League | 20 | 1 |
| 2 | Prince's League | 20 | 1 |
| 3 | Pro League | 24 | 1 |
| 4 | National | 24 | 1 |
| 5 | National II | 40 | 2 |
| 6 | National III | 64 | 4 |
| 7 | Régional | 16 | 1 |
| 8 | Régional II | 16 | 1 |
| 9 | Régional III | 32 | 2 |
| | **Total** | **256** | **14** |

Cette organisation est la structure de départ officielle.

Elle ne doit pas être modifiée automatiquement.

Seule la MFA peut modifier les règlements et les formats.

## 13. Groupes

Les divisions comportant plusieurs groupes utilisent une répartition automatique et aléatoire des clubs.

La distribution doit être cohérente et éviter les erreurs de doublons.

L'utilisateur doit pouvoir consulter et modifier les groupes si nécessaire.

## 14. Promotions et relégations

Les promotions et relégations sont calculées automatiquement en fonction :
- Des classements.
- Des règles de chaque division.
- Des barrages éventuels.
- Des sanctions administratives.

Les résultats sportifs déterminent les propositions de promotion et de relégation.

La MFA conserve le pouvoir de validation.

Elle peut annuler une promotion ou une relégation en cas d'infraction ou de situation administrative particulière.

Les conséquences sur les autres clubs doivent alors être recalculées proprement.

## 15. Barrages

Les barrages sont autorisés.

Chaque division peut posséder son propre format.

La MFA peut configurer :
- Les places qualificatives.
- Le nombre de participants.
- Les matchs aller-retour.
- Les finales.
- Les règles de prolongation.
- Les tirs au but.
- Les conséquences sportives.

Les participants peuvent être déterminés automatiquement ou manuellement.

## 16. Autres pays

Les pays étrangers sont représentés de manière simplifiée.

Pour chaque pays européen représenté, intégrer :
- Les clubs engagés dans les compétitions européennes.
- Trois ou quatre clubs supplémentaires de réserve.
- Les effectifs complets des clubs représentés.
- Les entraîneurs.
- Les stades.
- Les réputations.
- Les palmarès.
- Les finances simplifiées.
- Les transferts.
- Les performances européennes.

Les championnats étrangers ne sont pas simulés intégralement.

Les clubs représentés ne peuvent pas être promus ou relégués dans leurs championnats nationaux.

Leur hiérarchie est déterminée par une note de club évolutive.

Cette note tient notamment compte :
- De la qualité de l'effectif.
- De la réputation.
- Des performances européennes.
- Des titres.
- Des finances.
- De l'évolution sportive.

Les clubs étrangers peuvent évoluer et recruter, mais leur simulation institutionnelle et nationale reste moins détaillée que celle des clubs de Miréva. Leurs matchs effectivement simulés utilisent le même moteur complet. La génération des joueurs étrangers et la composition des sélections non couvertes doivent être définies et validées avant implémentation.

L'utilisateur fournira ultérieurement la liste des pays et les clubs représentés.

---

# PARTIE V : COMPÉTITIONS

## 17. Compétitions nationales

Intégrer :
- Championnats.
- Coupes.
- Supercoupes.
- Barrages.
- Matchs amicaux.
- Compétitions de jeunes.

Chaque compétition possède un règlement individuel.

La MFA peut modifier ses paramètres.

## 18. Coupe nationale

La coupe nationale de Miréva rassemble directement les 256 clubs.

Règles :
- Tirage au sort automatique.
- Participation directe de tous les clubs.
- Deux matchs par tour, aller et retour.
- Finale sur un match unique.
- Finale organisée au stade national.
- Aucun club ne bénéficie d'une qualification automatique.

Le système doit gérer huit tours au total : sept tours aller-retour et une finale unique, soit 509 matchs pour 256 participants, hors éventuels reports. Les règles de départage doivent être validées avant implémentation.

Les tirages doivent être enregistrés dans l'historique.

## 19. Compétitions européennes

Les compétitions européennes comprennent :
- Ligue des champions.
- Ligue Europa.
- Ligue Conférence.

Les clubs étrangers représentés et les clubs de Miréva peuvent y participer.

Les places de qualification sont configurables par la MFA.

Les quotas des pays étrangers sont également configurables.

Les performances européennes influencent :
- La réputation des clubs.
- Les coefficients des pays.
- Les classements historiques.
- Les valeurs des joueurs.
- Les revenus.
- L'attractivité des clubs.

## 20. Compétitions internationales

Prévoir :
- Coupe du monde.
- Championnat d'Europe.
- Qualifications.
- Ligue des nations.
- Matchs amicaux internationaux.
- Compétitions internationales de jeunes.

Les dates des trêves internationales sont définies dans le calendrier.

## 21. Compétitions personnalisées

La MFA peut créer de nouvelles compétitions nationales ou internationales.

Elle peut définir :
- Le nom.
- Le logo.
- Les couleurs.
- Les participants.
- Les qualifications.
- Le format.
- Les dates.
- Les récompenses.
- Les règles.
- Le lieu de la finale.

Chaque compétition possède sa propre identité graphique.

Les trophées peuvent être importés ou générés automatiquement à partir de son thème.

Les règlements ne changent jamais sans intervention de la MFA. Chaque version de règlement possède une date d’effet et reste associée aux compétitions historiques concernées.

---

# PARTIE VI : RÔLES ET CONTRÔLE

## 22. Système de rôles

Le joueur peut changer instantanément de rôle.

Les rôles principaux sont :
1. Directeur de la MFA.
2. Président de club.
3. EFL Manager.
4. Joueur.
5. Observateur.

L'interface et le tableau de bord doivent s'adapter au rôle actif.

## 23. Directeur de la MFA

Le joueur contrôle intégralement la MFA.

Il peut :
- Gérer toutes les divisions.
- Modifier les règlements.
- Organiser les compétitions.
- Gérer les licences.
- Contrôler les quotas européens.
- Valider les promotions.
- Annuler des décisions administratives.
- Sanctionner les clubs.
- Gérer les infractions.
- Autoriser les reports.
- Autoriser les changements de stade.
- Organiser les réunions.
- Gérer les rachats.
- Autoriser les fusions.
- Autoriser les disparitions de clubs.
- Créer de nouveaux clubs.
- Intervenir dans les clubs en difficulté.
- Contrôler les règles financières.

Les demandes doivent arriver dans un centre de contrôle institutionnel.

Les infractions sont détectées automatiquement, mais le joueur décide des sanctions importantes.

La MFA possède une réputation évolutive, mais aucune élection ne peut lui retirer son autorité.

Les consultations institutionnelles sont possibles, mais la décision finale appartient toujours au joueur.

## 24. Président de club

Le joueur contrôle cinq clubs :

- Impérial.
- Immortal.
- Origin.
- Valiant.
- Paradise.

Il est propriétaire unique et président de chacun d'eux.

Il ne peut pas être licencié de ses propres clubs.

Il peut gérer :
- Effectif.
- Transferts.
- Contrats.
- Entraîneur.
- Directeur sportif.
- Staff.
- Finances.
- Sponsors.
- Infrastructure.
- Stade.
- Billetterie.
- Abonnements.
- Merchandising.
- Supporters.
- Objectifs.
- Communication.

Le directeur sportif formule des recommandations, mais ne prend pas les décisions finales à la place du président.

Les autres clubs sont gérés par une IA.

## 25. EFL Manager

L'EFL Manager possède un accès complet à l'édition des joueurs.

Toutes les propriétés peuvent être modifiées :
- GEN.
- Potentiel.
- Attributs.
- Âge.
- Date de naissance.
- Nationalité.
- Postes.
- Pied fort.
- Valeur.
- Salaire.
- Contrat.
- Informations personnelles.

L'éditeur doit permettre les modifications groupées.

Toutes les modifications doivent être enregistrées dans un historique.

## 26. Carrière de joueur

Le joueur peut incarner :
- Alexandre Genestet.
- Dmitri Genestet.
- Laurent Genestet.

Chaque carrière possède une interface personnelle.

Le joueur peut gérer :
- Ses contrats.
- Ses demandes de transfert.
- Ses prêts.
- Ses négociations.
- Ses objectifs.
- Ses relations.
- Sa progression.
- Ses déclarations publiques.
- Sa retraite.

Il n'influence pas directement les résultats des matchs.

## 27. Mode observateur

Le mode observateur permet de suivre le monde sans diriger un club.

Il est possible de changer de rôle sans recommencer une partie.

---

# PARTIE VII : JOUEURS

## 28. Fiche joueur

Chaque joueur possède une fiche complète avec :

- Identité.
- Nationalité.
- Date de naissance.
- Âge.
- Poste principal.
- Postes secondaires.
- Pied fort.
- GEN.
- Potentiel.
- Attributs.
- Valeur marchande.
- Salaire.
- Contrat.
- Club.
- Forme.
- Moral.
- Personnalité.
- Relations.
- Blessures.
- Suspensions.
- Statistiques.
- Historique.

Le GEN est compris entre 1 et 99.

Le GEN et le potentiel sont affichés séparément.

Les attributs peuvent évoluer individuellement. La relation entre GEN, attributs, poste et potentiel, ainsi que la priorité des modifications manuelles de l’EFL Manager, doivent être définies et validées avant implémentation. Ne pas écraser silencieusement une modification manuelle.

Le potentiel peut lui-même évoluer.

## 29. Personnalité

Chaque joueur possède des traits de personnalité.

Exemples :
- Ambition.
- Loyauté.
- Professionnalisme.
- Discipline.
- Confiance.
- Exigences salariales.
- Leadership.
- Sociabilité.
- Individualisme.

Ces caractéristiques influencent ses décisions et ses relations.

## 30. Forme et moral

La forme et le moral sont deux systèmes distincts des attributs permanents.

Ils peuvent évoluer selon :
- Les performances.
- Le temps de jeu.
- Les résultats.
- Les relations.
- Le statut dans l'équipe.
- Les déclarations.
- Les négociations.
- Les événements personnels.

Le moral collectif est également distinct du moral individuel.

## 31. Progression

La progression dépend :
- De l'âge.
- Du temps de jeu.
- Des entraînements.
- De l'encadrement.
- Des infrastructures.
- De la personnalité.
- Des performances.
- Des blessures.
- De l'environnement sportif.

Les joueurs ne doivent pas progresser de façon identique.

Des progressions lentes, rapides, irrégulières et des stagnations doivent être possibles.

## 32. Génération de joueurs

Les nouveaux joueurs sont générés automatiquement.

La génération dépend :
- Du pays.
- De la nationalité.
- Du club.
- De l'académie.
- Du niveau de formation.
- Des besoins sportifs.
- Des tendances footballistiques.

Les noms doivent correspondre à la nationalité.

Les jeunes générés par les clubs de Miréva sont majoritairement mireviens.

Les talents exceptionnels doivent être rares.

## 33. Jeunes et réserves

Chaque club possède :
- Une équipe réserve.
- Une équipe U19.

Ces équipes ne sont pas intégrées directement dans la pyramide principale.

Les catégories de jeunes sont configurables : U15, U17, U19 et autres catégories éventuelles.

Les jeunes peuvent :
- S'entraîner avec les professionnels.
- Participer aux entraînements seniors.
- Jouer avec l'équipe première.
- Être promus.
- Être prêtés à un autre club de Miréva.

Les académies ont plusieurs niveaux.

Leur amélioration peut augmenter la qualité de la formation.

Les recruteurs peuvent découvrir des talents.

## 34. Carrière et retraite

Les joueurs peuvent :
- Changer de poste.
- Se spécialiser.
- Refuser un contrat.
- Demander un transfert.
- Demander un prêt.
- Se déclarer insatisfaits.
- Prendre leur retraite.

La durée maximale d'un contrat est de six ans.

Une retraite anticipée est possible.

À partir de 42 ans, le système doit proposer une décision de retraite selon les facteurs sportifs et personnels.

Après leur retraite, les joueurs peuvent devenir :
- Entraîneurs.
- Directeurs sportifs.
- Recruteurs.
- Consultants.
- Autres professionnels du football.

Les fiches historiques doivent rester accessibles.

## 35. Blessures et suspensions

Les blessures possèdent :
- Une gravité.
- Une durée.
- Un risque de récidive.
- Des conséquences éventuelles sur les attributs.

Elles peuvent survenir en match ou à l'entraînement.

Les suspensions dépendent des règlements des compétitions.

L'entraîneur doit automatiquement adapter son équipe lorsqu'un joueur est indisponible.

## 36. Nationalité sportive

Distinguer nationalité civile et nationalité sportive. Un joueur ne peut pas changer de nationalité sportive une fois celle-ci fixée. Les règles d’éligibilité initiale et de double nationalité doivent être validées.

Il ne peut représenter qu'une seule sélection nationale.

Les sélections nationales sont déterminées selon :
- GEN.
- Forme.
- Potentiel.
- Poste.
- Performances.
- Besoins de l'équipe.

---

# PARTIE VIII : ENTRAÎNEURS ET PERSONNEL

## 37. Staff des clubs

Chaque club possède :
- Entraîneur principal.
- Entraîneur adjoint.
- Directeur sportif.
- Préparateurs physiques.
- Entraîneurs spécialisés.
- Recruteurs.
- Analystes.
- Médecins.
- Kinésithérapeutes.

Chaque membre possède un profil, des compétences, une réputation, une expérience, un salaire et des ambitions.

## 38. Entraîneurs

Les entraîneurs possèdent notamment :
- Compétence tactique.
- Gestion humaine.
- Développement des jeunes.
- Expérience.
- Réputation.
- Philosophie.
- Formation préférée.
- Style de jeu.
- Adaptabilité.

Ils peuvent :
- Évoluer.
- Changer de club.
- Refuser une offre.
- Démissionner.
- Être licenciés.
- Prendre leur retraite.

Les entraîneurs peuvent développer leur philosophie avec l'expérience.

Leur historique de carrière doit être conservé.

## 39. Gestion sportive hybride

L'entraîneur gère automatiquement les décisions quotidiennes si le président ne souhaite pas intervenir.

Le joueur peut reprendre le contrôle de :
- La composition.
- Le banc.
- La formation.
- Les tactiques.
- Les remplacements.
- Les tireurs de coups de pied arrêtés.
- Le capitaine.
- Les vice-capitaines.
- Les entraînements.

Le choix automatique est activé par défaut lorsque le joueur ne décide pas.

## 40. Tactiques

Les styles tactiques comprennent notamment :
- Possession.
- Contre-attaque.
- Pressing haut.
- Bloc bas.
- Jeu direct.
- Construction courte.
- Transitions rapides.

Les entraîneurs peuvent adapter leur tactique au score et à l'adversaire.

Les tactiques peuvent être sauvegardées et réutilisées.

Les philosophies des clubs peuvent évoluer sur plusieurs décennies.

---

# PARTIE IX : MATCHS

## 41. Moteur de simulation

Le moteur doit produire des matchs crédibles.

Il doit utiliser :
- GEN.
- Attributs.
- Forme.
- Moral.
- Fatigue.
- Cohésion.
- Tactiques.
- Qualité de l'entraîneur.
- Avantage du terrain.
- Conditions extérieures.

Les différences de niveau doivent influencer les probabilités sans rendre les résultats déterministes.

Les surprises sont possibles.

Un club de National III doit pouvoir battre un club de King's League en coupe dans des circonstances crédibles.

## 42. Visualisation 2D

Créer un terrain de football en deux dimensions.

Il doit permettre de visualiser :
- Les positions.
- Les déplacements.
- Les actions.
- Les buts.
- Les remplacements.
- Les événements importants.

La visualisation est accompagnée de commentaires en direct et de statistiques.

Aucun moteur 3D n'est demandé.

## 43. Contrôle du match

Le joueur peut :
- Accélérer.
- Ralentir.
- Mettre en pause.
- Terminer le match.
- Consulter les événements précédents.
- Examiner les statistiques.

Les matchs sont toujours simulés avec le niveau de détail complet, qu’ils soient regardés ou non. La visualisation 2D consomme les événements du même moteur et ne produit pas de résultats indépendants.

Il n'existe pas de réglage simplifié/standard/complet.

Un seul match peut être regardé en direct. Les autres rencontres simultanées sont simulées normalement.

## 44. Événements

Les matchs comprennent :
- Buts.
- Passes décisives.
- Cartons.
- Blessures.
- Remplacements.
- Occasions.
- Arrêts.
- Hors-jeu.
- Décisions arbitrales.
- Prolongations.
- Tirs au but.

## 45. Statistiques

Conserver :
- Tirs.
- Tirs cadrés.
- Possession.
- Précision des passes.
- Duels.
- Tacles.
- Interceptions.
- Arrêts.
- Occasions créées.
- Distance parcourue.
- Notes des joueurs.

Les statistiques doivent être disponibles pour chaque match et conservées dans les archives.

## 46. Conditions extérieures

Les matchs prennent en compte :
- Météo.
- Température.
- Altitude.
- État de la pelouse.
- Conditions du stade.

## 47. Arbitres et VAR

Chaque arbitre possède un profil et un historique.

Le système prend en compte :
- Expérience.
- Réputation.
- Évaluations.
- Statistiques.
- Erreurs.
- Décisions controversées.

La VAR peut intervenir selon les règles de la compétition.

---

# PARTIE X : TRANSFERTS

## 48. Marché des transferts

Créer un marché des transferts entièrement simulé.

Les clubs peuvent :
- Acheter.
- Vendre.
- Prêter.
- Négocier.
- Proposer des échanges.
- Ajouter des clauses.
- Ajouter des bonus.
- Ajouter des pourcentages à la revente.

Les négociations doivent être progressives.

Les clubs peuvent formuler des contre-propositions.

## 49. Agents

Les agents existent dans le monde.

Ils peuvent :
- Représenter les joueurs.
- Conseiller les joueurs.
- Influencer les négociations.
- Participer aux transferts.
- Demander des commissions.
- Défendre les intérêts de leurs clients.

Les joueurs restent décisionnaires de leur carrière et peuvent négocier directement leurs contrats.

Ils peuvent être représentés par un agent ou gérer leurs intérêts sans agent.

## 50. Contrats

Les contrats peuvent comporter :
- Salaire.
- Durée.
- Prime à la signature.
- Bonus de présence.
- Bonus de buts.
- Bonus de passes décisives.
- Bonus de victoires.
- Clause libératoire.
- Autres clauses configurables.

La durée maximale est de six ans.

Les joueurs peuvent refuser une prolongation.

Ils peuvent demander un transfert en cas d'insatisfaction.

## 51. Prêts

Les prêts entre clubs de Miréva sont autorisés.

Les prêts impliquant un club étranger ne sont pas autorisés : seuls les prêts entre clubs de Miréva sont permis.

Les prêts peuvent inclure des conditions configurables.

## 52. Fenêtres de transferts

Les périodes de transfert sont communes à tous les pays représentés.

Un mercato hivernal est intégré.

Les règles sont configurables.

## 53. Valeurs et rumeurs

Les valeurs marchandes évoluent selon :
- GEN.
- Potentiel.
- Âge.
- Contrat.
- Performances.
- Réputation.
- Poste.
- Demande du marché.
- Situation financière des clubs.

Les rumeurs de transfert possèdent plusieurs niveaux :
- Intérêt.
- Discussions.
- Négociations avancées.
- Transfert imminent.
- Transfert officiel.

## 54. Historique

Conserver tous les transferts avec :
- Date.
- Club vendeur.
- Club acheteur.
- Joueur.
- Montant.
- Clauses.
- Valeur estimée.
- Type d'opération.

Créer des records de transferts par club, pays, division, compétition et période historique.

---

# PARTIE XI : FINANCES ET CLUBS

## 55. Structure financière

Chaque club possède un budget global librement utilisable.

Il n'existe pas d'obligation de répartir les dépenses en enveloppes distinctes.

Un club peut dépenser davantage que ses recettes et passer en solde négatif.

Il n'existe pas de dette bancaire ou de créancier externe.

Le propriétaire peut injecter de l'argent, mais ne peut pas retirer librement des fonds.

Chaque club possède un propriétaire unique.

## 56. Propriétaires

Les propriétaires des clubs gérés par l'IA sont générés automatiquement.

Ils possèdent :
- Une personnalité.
- Des ambitions.
- Une fortune.
- Une stratégie.
- Un style de gestion.

La MFA peut intervenir lorsqu'un propriétaire met son club en danger.

Les rachats de clubs et changements de propriétaires peuvent être soumis à l'approbation de la MFA.

Les cinq clubs contrôlés par l'utilisateur restent sous son contrôle et ne peuvent pas être vendus automatiquement.

## 57. Revenus

Les revenus comprennent :
- Billetterie.
- Abonnements.
- Merchandising.
- Sponsors.
- Droits télévisuels.
- Primes.
- Revenus européens.

Les droits télévisuels sont simulés.

Les sponsors peuvent signer des contrats sur plusieurs saisons avec des objectifs et des revenus variables.

## 58. Billetterie

Chaque club choisit ses prix :
- Billets.
- Abonnements.
- Produits dérivés.

La fréquentation dépend :
- De la réputation.
- De l'adversaire.
- De l'importance du match.
- De la capacité du stade.
- Du prix des places.
- De l'intérêt des supporters.

## 59. Économie

L'économie générale reste normalement stable.

Il n'existe pas d'inflation automatique ou de cycles économiques imposés.

La MFA peut modifier l'environnement économique si l'utilisateur le décide.

## 60. Sponsors

Les sponsors possèdent :
- Des contrats.
- Des durées.
- Des revenus.
- Des objectifs.
- Des conditions.
- Des possibilités de rupture.

Les résultats sportifs et la réputation peuvent influencer les partenariats.

## 61. Infrastructures

Chaque club possède :
- Un stade.
- Un centre d'entraînement.
- Une académie.
- Un réseau de recrutement.
- Des installations médicales.

Les installations possèdent des niveaux.

Elles peuvent être améliorées et agrandies.

Les stades peuvent être rénovés, remplacés, reconstruits ou démolis.

Leur histoire doit être conservée.

## 62. Supporters

Les supporters évoluent en nombre selon :
- Les résultats.
- La réputation.
- Les trophées.
- Les performances.
- L'identité du club.
- Les événements.

Différentes catégories existent :
- Ultras.
- Supporters classiques.
- Abonnés.
- Occasionnels.
- Autres catégories configurables.

Les supporters influencent l'ambiance et les revenus.

Le président de l'utilisateur ne peut pas être renvoyé par les supporters.

## 63. Identité des clubs

L'identité d'un club peut être modifiée même en cours de saison.

Éléments personnalisables :
- Nom.
- Logo.
- Couleurs.
- Maillots.
- Surnom.
- Stade.
- Histoire.
- Palmarès.

La MFA peut autoriser :
- Fusions.
- Changements de nom.
- Disparitions.
- Créations de nouveaux clubs.

Les nouveaux clubs peuvent remplacer les clubs disparus ou compléter les divisions.

---

# PARTIE XII : MFA ET RÈGLEMENTS

## 64. Centre de contrôle

Créer une interface centrale pour la MFA.

Elle doit afficher :
- Demandes des clubs.
- Infractions.
- Sanctions.
- Licences.
- Reports de matchs.
- Modifications réglementaires.
- Rachats.
- Fusions.
- Changements administratifs.
- Problèmes financiers.

Les demandes peuvent être acceptées, refusées ou modifiées.

## 65. Règlements

La MFA peut modifier :
- Formats des divisions.
- Nombre de clubs.
- Promotions.
- Relégations.
- Barrages.
- Qualifications européennes.
- Calendriers.
- Règles financières.
- Licences.
- Effectifs autorisés.
- Règles disciplinaires.

Les règlements doivent être historisés.

## 66. Licences

Les licences professionnelles vérifient les finances.

Elles ne doivent pas imposer de contrôle automatique du stade, des infrastructures ou de l'administration.

## 67. Sanctions

La MFA peut appliquer :
- Amendes.
- Retraits de points.
- Interdictions de recrutement.
- Relégations administratives.
- Exclusions.

Les affaires disciplinaires doivent posséder :
- Une enquête.
- Des éléments de preuve.
- Un rapport.
- Une décision.
- Une sanction éventuelle.

Les décisions sont conservées dans l'historique.

---

# PARTIE XIII : ÉQUIPES NATIONALES

## 68. Sélections

Les joueurs étrangers peuvent représenter leur pays.

Les sélections sont réalisées selon :
- GEN.
- Forme.
- Potentiel.
- Poste.
- Performances.
- Besoins tactiques.

Un joueur ne peut pas changer de sélection nationale.

## 69. Compétitions

Intégrer :
- Coupe du monde.
- Championnat d'Europe.
- Qualifications.
- Ligue des nations.
- Matchs amicaux.
- Compétitions de jeunes.

Les sélectionneurs possèdent des profils et des tactiques.

## 70. Classements internationaux

Créer :
- Classement mondial des sélections.
- Coefficients des pays.
- Historique des performances.
- Statistiques internationales des joueurs.

Les coefficients européens influencent les places de qualification des clubs.

---

# PARTIE XIV : MÉDIAS ET IMMERSION

## 71. Actualités

Créer un flux d'actualités avec les catégories suivantes :
- Transferts.
- Résultats.
- Compétitions.
- Finances.
- Joueurs.
- Entraîneurs.
- Institutions.

Les actualités sont générées automatiquement à partir des événements réels du monde simulé.

## 72. Journalistes et médias

Les médias possèdent :
- Une identité.
- Des journalistes.
- Des spécialités.
- Une fiabilité.
- Une orientation éditoriale.

Leur comportement reste simplifié.

## 73. Déclarations

Les joueurs, entraîneurs et présidents peuvent faire des déclarations.

Les joueurs peuvent exprimer :
- Satisfaction.
- Mécontentement.
- Ambition.
- Frustration.
- Attachement.
- Volonté de départ.

Les déclarations peuvent influencer la réputation et les relations.

## 74. Conférences de presse

Les conférences de presse sont facultatives.

Elles fonctionnent avec un système simplifié de questions-réponses.

Le joueur peut choisir de participer ou de refuser.

Les réponses peuvent avoir des conséquences sur :
- Réputation.
- Relations.
- Moral.
- Médias.
- Supporters.

## 75. Réseaux sociaux

Créer un système simplifié de réactions sur les réseaux sociaux.

Les réactions dépendent des événements et de leur importance.

## 76. Rivalités

Les rivalités peuvent être :
- Définies manuellement.
- Générées automatiquement.

Elles évoluent selon :
- Les confrontations.
- Les résultats.
- Les événements.
- Les transferts.
- Les déclarations.
- Les titres.

## 77. Événements exceptionnels

Le jeu peut générer des événements rares :
- Scandales financiers.
- Crises internes.
- Départs d'entraîneurs.
- Performances historiques.
- Records.
- Déclarations importantes.
- Conflits institutionnels.

Ces événements doivent rester rares et crédibles.

---

# PARTIE XV : HISTOIRE ET PATRIMOINE

## 78. Historique complet

Chaque saison doit conserver :
- Classements.
- Résultats.
- Statistiques.
- Transferts.
- Effectifs.
- Palmarès.
- Entraîneurs.
- Événements.
- Records.
- Finances.

Les données de chaque saison doivent rester consultables.

## 79. Carrières historiques

Chaque joueur possède un historique complet :
- Saison.
- Club.
- Compétition.
- Matchs.
- Buts.
- Passes décisives.
- Cartons.
- Notes.
- Titres.
- Récompenses.
- Sélections nationales.

Les entraîneurs possèdent également une carrière historique complète.

## 80. Records

Créer un registre complet des records.

Les joueurs peuvent battre des records historiques.

Lorsqu'un record important est battu, le jeu peut générer une actualité.

Les records doivent être consultables par :
- Joueur.
- Club.
- Pays.
- Division.
- Compétition.
- Période.

## 81. Hall of Fame

Chaque cérémonie annuelle peut intégrer une ou plusieurs nouvelles personnalités.

Les clubs peuvent désigner leurs légendes.

Les clubs peuvent retirer des numéros de maillot.

## 82. Chronologies

Chaque club possède une chronologie.

Les anniversaires importants sont signalés :
- 25 ans.
- 50 ans.
- 75 ans.
- 100 ans.
- Autres dates importantes.

L'historique des stades doit également être conservé.

## 83. Rapports annuels

À la fin de chaque saison, produire un rapport complet comprenant :
- Classements.
- Champions.
- Relégations.
- Promotions.
- Transferts.
- Statistiques.
- Records.
- Récompenses.
- Finances.
- Événements.
- Bilan des clubs.

## 84. Encyclopédie

Créer une encyclopédie interactive regroupant :
- Clubs.
- Joueurs.
- Entraîneurs.
- Compétitions.
- Pays.
- Records.
- Événements.
- Palmarès.
- Histoire.

---

# PARTIE XVI : INTERFACE ET EXPÉRIENCE UTILISATEUR

## 85. Direction artistique

L'interface doit être :
- Moderne.
- Épurée.
- Professionnelle.
- Facile à comprendre.
- Agréable à consulter.
- Dense sans être encombrée.

S'inspirer des jeux de gestion sportive modernes sans reproduire leurs interfaces à l'identique.

Thème sombre par défaut.

Le thème et les couleurs peuvent être personnalisés.

## 86. Navigation

Prévoir :
- Une barre latérale permanente.
- Une barre supérieure.
- La date actuelle.
- Le rôle actif.
- Un bouton de progression du temps.
- Un accès rapide aux notifications.

## 87. Tableau de bord

Le tableau de bord dépend du rôle actif.

Il est personnalisable.

L'utilisateur peut :
- Ajouter des modules.
- Retirer des modules.
- Déplacer les modules.
- Modifier leur organisation.

## 88. Pages

Créer au minimum :
- Accueil.
- Calendrier.
- Championnats.
- Clubs.
- Joueurs.
- Entraîneurs.
- Transferts.
- Compétitions.
- Équipes nationales.
- Finances.
- Actualités.
- Historique.
- MFA.
- Paramètres.
- Éditeurs.

## 89. Personnalisation

L'utilisateur peut modifier :
- Couleurs.
- Taille du texte.
- Densité des tableaux.
- Modules.
- Notifications.
- Sons.
- Profils d'interface.

Les profils peuvent être associés aux différents rôles.

## 90. Graphiques

Créer des graphiques interactifs pour :
- Classements.
- Performances.
- Statistiques.
- Finances.
- Progression.
- Évolution des joueurs.
- Historique des clubs.

## 91. Recherche et comparaison

Créer une recherche globale permettant de trouver :
- Joueurs.
- Clubs.
- Entraîneurs.
- Compétitions.
- Matchs.
- Événements.

Créer des comparateurs :
- Joueurs.
- Clubs.
- Entraîneurs.
- Compétitions.

## 92. Visuels

Permettre l'importation de :
- Logos.
- Drapeaux.
- Portraits.
- Images de stades.
- Trophées.

Lorsqu'une image manque, générer automatiquement un visuel temporaire adapté au thème.

Créer :
- Éditeur de maillots.
- Cartes de joueurs.
- Identités de compétitions.
- Visuels de trophées.

## 93. Écrans complémentaires

Créer :
- Écran de démarrage.
- Nouvelle partie.
- Continuer.
- Charger une sauvegarde.
- Paramètres.
- Éditeur.
- Historique des versions.

Un assistant de création de partie permet de configurer les paramètres initiaux.

Les écrans de chargement peuvent afficher des actualités, anecdotes historiques et informations sur les clubs.

Créer un tutoriel interactif et un guide intégré.

## 94. Langue et appareils

Langue initiale : français.

L'architecture doit permettre d'ajouter d'autres langues plus tard.

La priorité est l'utilisation sur ordinateur Windows.

Le téléphone n'est pas une priorité.

L’interface doit rester utilisable sur différentes résolutions et tailles d’écran Windows, y compris les tablettes Windows. Aucun portage mobile ou autre système n’est demandé.

---

# PARTIE XVII : SAUVEGARDES, IMPORTS ET SÉCURITÉ DES DONNÉES

## 95. Sauvegarde principale

Le jeu possède un monde principal unique. Les sauvegardes et points de restauration sont des états de ce même monde, non des univers actifs supplémentaires. Le bac à sable et les mondes de test sont isolés.

Il ne doit pas multiplier automatiquement les branches alternatives.

## 96. Sauvegardes automatiques

Créer une sauvegarde automatique après chaque progression du temps.

Ne pas imposer une sauvegarde automatique supplémentaire après chaque journée simulée.

## 97. Points de restauration

Le joueur peut créer manuellement un point de restauration avant une décision importante.

Il peut charger un état antérieur sans détruire immédiatement la possibilité de récupérer son état précédent.

## 98. Mode bac à sable

Créer un mode bac à sable indépendant du monde principal.

Il ne doit jamais modifier la sauvegarde principale sans action explicite.

## 99. Historique des actions

Enregistrer :
- Qui a effectué la modification.
- Quand.
- Depuis quel rôle.
- Quelle donnée a été modifiée.
- Ancienne valeur.
- Nouvelle valeur.

L'historique doit concerner les actions de l'utilisateur et les changements automatiques importants du moteur.

## 100. Annulation

Permettre d'annuler les actions récentes lorsque cela est possible.

Une action ayant déjà provoqué des événements irréversibles ne doit pas être annulée silencieusement.

Dans ce cas, expliquer les conséquences et proposer une restauration adaptée.

## 101. Import et export

Formats :
- JSON.
- CSV.
- Excel.

Données importables :
- Joueurs.
- Clubs.
- Effectifs.
- Compétitions.
- Paramètres.

Les fichiers doivent être validés avant leur intégration.

Les erreurs doivent être clairement signalées.

## 102. Historique des versions du logiciel

Conserver un historique des versions.

Permettre un retour à une version précédente lorsque le schéma des données est compatible. Sinon, bloquer l’ouverture et proposer une restauration compatible sans écraser la sauvegarde actuelle. Ne jamais garantir une rétrocompatibilité non testée.

Les migrations de base de données doivent être contrôlées et réversibles lorsque cela est possible.

---

# PARTIE XVIII : CONFIGURATION ET AUTONOMIE

## 103. Configuration globale

La MFA peut modifier les paramètres généraux de simulation.

Les paramètres doivent être accessibles depuis une interface graphique.

Il ne doit pas être nécessaire de modifier le code.

## 104. Autonomie de l'IA

L'utilisateur peut configurer les décisions laissées à l'IA.

Exemples :
- Compositions.
- Tactiques.
- Recrutement.
- Gestion financière.
- Renouvellement des contrats.
- Gestion du staff.
- Entraînements.
- Décisions sportives.

Les profils d'autonomie peuvent être sauvegardés et réutilisés.

## 105. Clubs de l'IA

Chaque club géré par l'IA possède :
- Des objectifs sportifs.
- Des objectifs financiers.
- Une politique de recrutement.
- Une philosophie.
- Une stratégie.
- Une direction.
- Un entraîneur.

L'IA doit prendre des décisions cohérentes avec l'identité et les moyens du club.

## 106. Évolution du monde

Les tendances tactiques peuvent évoluer au fil des décennies.

Les profils de joueurs générés doivent tenir compte des tendances du football.

Les pays, les clubs et les sélections voient leur réputation évoluer.

L'évolution économique reste stable par défaut, sauf intervention de la MFA.

---

# PARTIE XIX : TESTS, CONTRÔLES ET QUALITÉ

## 107. Tests automatiques

Créer des tests pour :
- Classements.
- Résultats.
- Promotions.
- Relégations.
- Barrages.
- Calendriers.
- Transferts.
- Contrats.
- Finances.
- Progression.
- Blessures.
- Sauvegardes.
- Imports.
- Exports.
- Historique.

## 108. Tests de cohérence

Vérifier automatiquement :
- Qu’un joueur ne possède pas deux contrats principaux actifs ni deux inscriptions sportives incompatibles simultanément. En cas de prêt, distinguer le club propriétaire du contrat et le club d’accueil.
- Qu'un joueur ne joue pas lorsqu'il est suspendu.
- Qu'un joueur ne joue pas lorsqu'il est blessé.
- Qu'un match ne possède pas de doublon.
- Qu'un classement correspond aux résultats.
- Que les statistiques correspondent aux événements.
- Que les transferts respectent les contrats.
- Que les calendriers ne contiennent pas de conflits impossibles.
- Que les finances sont correctement calculées.
- Que les compétitions respectent leurs règlements.

## 109. Diagnostic

Créer :
- Journal technique.
- Journal des erreurs.
- Système de diagnostic.
- Contrôle de cohérence.
- Analyse de l'équilibre du monde.

## 110. Performances

Le jeu doit être optimisé pour plusieurs dizaines de saisons.

Prévoir un chargement progressif.

Les données non nécessaires ne doivent pas toutes être chargées simultanément.

Les opérations importantes doivent afficher une progression visible.

## 111. Règles de développement

- Ne jamais créer de bouton sans fonctionnalité.
- Ne jamais prétendre qu'un système est terminé s'il ne fonctionne pas.
- Ne jamais supprimer des fonctionnalités sans autorisation.
- Ne jamais perdre de données historiques.
- Ne jamais modifier automatiquement les règles du monde.
- Ne jamais simplifier silencieusement la simulation.
- Ne jamais inventer des données lors d'un import.
- Ne jamais créer une dépendance obligatoire à Internet.
- Ne jamais fusionner tous les modules dans un fichier unique.
- Toujours tester les nouvelles fonctionnalités.
- Toujours vérifier la compatibilité avec les anciens systèmes.
- Toujours documenter les changements techniques importants.

---

# PARTIE XX : ORDRE DE DÉVELOPPEMENT

## 112. Méthode générale

Le développement doit être progressif.

Il est possible d'enchaîner plusieurs modules avant une validation globale, mais chaque module doit posséder ses propres tests.

Ne pas tenter de générer immédiatement l'intégralité du logiciel.

## 113. Phases

### Phase 1 : Fondations techniques
- Application Windows.
- Architecture.
- Base de données.
- Navigation.
- Sauvegardes.
- Journal technique.

### Phase 2 : Monde footballistique
- Miréva.
- Pays étrangers.
- Divisions.
- Clubs.
- Effectifs.
- Compétitions.

### Phase 3 : Joueurs et staff
- Profils.
- GEN.
- Potentiel.
- Attributs.
- Progression.
- Contrats.
- Entraîneurs.
- Personnel.

### Phase 4 : Moteur de matchs
- Simulation.
- Tactiques.
- Arbitrage.
- Statistiques.
- Visualisation 2D.

### Phase 5 : Temps et calendrier
- Dates.
- Simulation des événements.
- Saisons.
- Interruption.
- Bilans.

### Phase 6 : Transferts
- Marché.
- Négociations.
- Agents.
- Prêts.
- Rumeurs.

### Phase 7 : Gestion des clubs
- Finances.
- Sponsors.
- Supporters.
- Infrastructures.
- Stades.

### Phase 8 : MFA
- Gouvernance.
- Règlements.
- Sanctions.
- Licences.
- Décisions.

### Phase 9 : International
- Sélections.
- Compétitions.
- Classements.
- Coefficients.

### Phase 10 : Histoire
- Archives.
- Records.
- Hall of Fame.
- Récompenses.
- Encyclopédie.

### Phase 11 : Immersion
- Médias.
- Actualités.
- Rivalités.
- Événements.
- Conférences.

### Phase 12 : Finitions
- Personnalisation.
- Import/export.
- Optimisation.
- Tests globaux.
- Installation Windows.

---

# PARTIE XXI : PREMIÈRE MISSION DU DÉVELOPPEUR

Avant de commencer à programmer, tu dois réaliser les opérations suivantes :

1. Analyser l'intégralité du cahier des charges.
2. Identifier les dépendances entre les systèmes.
3. Définir l'architecture définitive.
4. Proposer l'organisation exacte des dossiers.
5. Définir les principales tables de la base de données.
6. Définir les relations entre les entités.
7. Identifier les risques de performance.
8. Définir la stratégie de sauvegarde.
9. Définir les tests nécessaires.
10. Établir le calendrier de développement.

Présenter cette proposition et attendre mon accord explicite avant de commencer la première phase.

Ne pas générer une simple maquette vide.

Ne pas remplacer les systèmes complexes par des exemples simplifiés sans autorisation.

Lorsque des données initiales manquent, utiliser uniquement des données temporaires clairement identifiées dans des mondes de développement séparés. Ne jamais compléter silencieusement les données officielles. Lister les champs manquants et bloquer le lancement officiel si nécessaire.

Les informations de départ seront intégrées progressivement.

---

# PARTIE XXII : RÈGLES FONDAMENTALES ET PRIORITÉS FINALES

Ce projet doit respecter les principes suivants durant toute sa conception :

**1. Le monde doit être vivant.**  
Les clubs, joueurs, entraîneurs et compétitions doivent évoluer même lorsque l'utilisateur ne prend aucune décision.

**2. Les données doivent être cohérentes.**  
Chaque événement doit avoir des conséquences logiques sur les autres systèmes.

**3. L'histoire doit être conservée.**  
Une saison passée ne doit jamais disparaître de l'univers.

**4. L'utilisateur garde le contrôle.**  
La MFA, les cinq clubs présidentiels et les joueurs contrôlables doivent respecter les pouvoirs définis.

**5. L'automatisation doit rester configurable.**  
L'utilisateur choisit les décisions qu'il souhaite déléguer.

**6. La simulation doit rester crédible.**  
Les résultats ne doivent pas être déterminés uniquement par le GEN.

**7. Le logiciel doit être réellement fonctionnel.**  
Aucune fonctionnalité fictive, aucun bouton décoratif et aucune promesse non vérifiée.

**8. Le projet doit être durable.**  
L'architecture doit permettre de faire évoluer le jeu sur plusieurs années de développement.

**9. Les performances ne doivent pas justifier une suppression silencieuse.**  
Toute réduction de profondeur nécessite l'accord de l'utilisateur.

**10. Le résultat doit être un véritable univers footballistique autonome.**

---

# PARTIE XXIII : PROTOCOLE DE DÉVELOPPEMENT ET VALIDATION

## 114. Décisions et périmètre

Conserver toutes les exigences des parties précédentes. Les décisions techniques locales et réversibles peuvent être prises et documentées. Toute modification métier, réduction de profondeur, suppression de fonctionnalité ou changement majeur d’architecture exige mon accord. Pour chaque ambiguïté, indiquer les sections concernées, les conséquences, les options et la recommandation. Regrouper les questions bloquantes et ne pas redemander les informations déjà fournies.

## 115. Organisation et continuité

Créer un dossier indépendant des autres projets après validation de la première mission. Initialiser Git localement. Maintenir README.md, CLAUDE.md (instructions courtes et références), SPECIFICATIONS.md (ce document), ARCHITECTURE.md, ROADMAP.md, PROGRESS.md, CHANGELOG.md, DECISIONS.md, KNOWN_ISSUES.md, DATABASE.md, TESTING.md, PERFORMANCE.md et HANDOVER.md. Ne pas dupliquer inutilement le cahier des charges dans chaque fichier. À chaque reprise, lire les documents pertinents, inspecter Git et vérifier l’état réel du code. Ne pas modifier les fichiers extérieurs au projet sans autorisation. Ne pas publier le dépôt sans accord.

## 116. Versions et critères d’acceptation

Décomposer les douze phases en versions testables, avec dépendances, objectifs, critères mesurables, risques et livrables. Prévoir dès les fondations les contrats d’interface du calendrier, des événements, des règlements et de l’historique, même si leurs fonctionnalités complètes arrivent plus tard. Construire progressivement des parcours fonctionnels de bout en bout. Ne pas passer à une phase majeure sans validation. Distinguer développé, testé, livré et validé par l’utilisateur. Un prototype explicitement identifié ne vaut pas fonctionnalité finale.

## 117. Intégrité et architecture des données

Utiliser des identifiants permanents, clés étrangères, contraintes d’unicité, index, migrations versionnées et transactions atomiques. Séparer état courant, événements et archives, sans perdre les relations historiques. Versionner les règlements et les paramètres de simulation. Stocker les montants monétaires en unités entières minimales ou en décimaux exacts, jamais en flottants binaires pour la comptabilité. Prévoir un journal financier vérifiable, des dates d’effet et des opérations idempotentes. Les transferts, prêts, contrats, résultats, paiements et transitions de saison doivent rester cohérents après interruption. Définir les règles de correction historique et de recalcul avant implémentation.

## 118. Moteur reproductible et IA locale

Séparer strictement moteur, stockage et interface. Le moteur doit être exécutable sans interface pour les tests. Utiliser une génération pseudo-aléatoire reproductible, conserver graines, états et version du moteur nécessaires au diagnostic. Garantir que les mêmes conditions initiales, décisions et version du moteur donnent les mêmes résultats, y compris sans affichage. La 2D et les commentaires utilisent les événements réels. L’IA des clubs, joueurs, agents, propriétaires, entraîneurs et médias repose sur des comportements locaux configurables, sans API externe obligatoire. Documenter les principales raisons des décisions automatiques.

## 119. Temps, calendrier et interruptions

Créer un ordonnanceur central avec ordre déterministe des événements simultanés, identifiants uniques, priorités et reprise fiable. Empêcher les doubles traitements et les conflits de calendrier. Une décision obligatoire bloque le temps pour tous les rôles ; permettre d’accéder au rôle habilité. Une interruption doit conserver un état cohérent et reprendre sans répéter les événements validés. Distinguer sauvegarde automatique visible après chaque commande de progression et transactions techniques de récupération pendant cette commande. Définir les règles de reprise et de retour arrière avant implémentation.

## 120. Sauvegardes et migrations

Prévoir sauvegardes cohérentes, vérification d’intégrité, récupération après crash, protection contre les écritures concurrentes et sauvegarde avant migration. Tester les migrations sur des copies. Ne jamais écraser une sauvegarde saine par une sauvegarde corrompue. Le retour à une ancienne version est conditionné à la compatibilité vérifiée ; proposer sinon un point de restauration compatible. Isoler strictement le bac à sable. Tester les restaurations et la fermeture forcée pendant les opérations critiques.

## 121. Données et imports

Distinguer données officielles, données générées pendant la partie et données synthétiques de test. Utiliser des bases séparées pour les tests. Pour chaque import : aperçu, validation du schéma, contrôle des références et doublons, rapport des erreurs, confirmation, transaction et possibilité de restauration. Ne jamais inventer une donnée officielle ni exécuter des macros ou du code issu d’un fichier importé. Définir les unités, formats de dates et conventions d’identifiants. Prévoir un export documenté et réimportable lorsque pertinent.

## 122. Performances

Mesurer sur une configuration de référence à convenir : temps de simulation d’une journée, d’un mois et d’une saison, mémoire, CPU, taille de base, temps de démarrage et réactivité de l’interface. Exécuter les calculs intensifs hors du thread d’interface. Prévoir pagination, index, traitements par lots et chargements à la demande. Définir les budgets de performance avec l’utilisateur avant de les considérer comme des critères contractuels. Tester progressivement 1, 5, 10, 25, 50 et 74 saisons, puis au-delà de 2101. Les tests longs utilisent des mondes isolés et des règles explicites pour traiter les décisions obligatoires sans intervention humaine. Ne pas réduire la précision ni supprimer les archives pour réussir un benchmark. Rapporter les mesures réelles, la configuration, le volume de données et les limites observées.

## 123. Tests et équilibre de simulation

Prévoir tests unitaires, intégration, non-régression, invariants, imports, migrations, restauration, interface et installation Windows. Tester les cas limites : égalités de classement, barrages, sanctions, changements de format, prêts, contrats expirés, reports, changements de rôle, crash pendant un transfert et passage de saison. Vérifier la distribution des scores, des surprises, des blessures, de la progression, des retraites, des finances et des transferts sur plusieurs graines. Détecter les dérives de population et d’économie sur plusieurs décennies. Les seuils sportifs et statistiques doivent être proposés et validés, non inventés comme règles officielles. Ne jamais supprimer ou affaiblir un test uniquement pour le faire réussir.

## 124. Interface et preuves visuelles

Tester l’application réellement exécutée aux résolutions 1280 × 720, 1920 × 1080, 2560 × 1440 et 3840 × 2160 lorsque l’environnement le permet. Vérifier navigation, lisibilité, tableaux, fenêtres, accessibilité clavier, erreurs et états de chargement. Fournir des captures réelles pour chaque version modifiant l’interface ; identifier clairement les résolutions non testées. Ne pas présenter une maquette comme une application fonctionnelle. Les visuels temporaires doivent être identifiés ; vérifier les licences des ressources utilisées.

## 125. Sécurité et distribution Windows

Limiter les permissions de l’application et des commandes Tauri aux besoins réels. Valider les entrées, utiliser des requêtes paramétrées, empêcher les chemins d’import dangereux et protéger les fichiers de sauvegarde. Ne pas intégrer de secrets. Vérifier les licences et vulnérabilités des dépendances. Prévoir un installateur Windows et les dépendances nécessaires au fonctionnement hors ligne. Les mises à jour doivent être facultatives, préserver les données et pouvoir être installées localement. Tester installation, lancement, mise à jour et désinstallation sans suppression involontaire des sauvegardes.

## 126. Rapport de livraison et reprise

Pour chaque version, fournir : fonctionnalités terminées, partielles et non commencées ; fichiers modifiés ; commandes de lancement ; tests réellement exécutés et résultats ; benchmarks ; captures disponibles ; problèmes connus ; décisions techniques ; écarts au cahier des charges ; prochaine étape. Créer un commit cohérent et réserver les tags de validation aux versions approuvées. En cas d’interruption, actualiser HANDOVER.md et PROGRESS.md avec l’état exact, les opérations inachevées et les commandes de reprise. Ne jamais inventer un résultat, un test, une capture ou un build.

## 127. Décisions métier à soumettre avant les modules concernés

- Départage des classements, nombre de montées/descentes, formats de barrages et traitement des sanctions.
- Règles de départage de la coupe, calendrier et contraintes de repos.
- Formats européens et internationaux, quotas, coefficients, composition des sélections et vivier de joueurs étrangers.
- Formule du GEN, échelles d’attributs et de potentiel, règles de progression, priorité des modifications de l’éditeur.
- Définition des effectifs, inscriptions, contrats, prêts, fenêtres de transfert et règles de retraite.
- Monnaie, périodicité des paiements, financement des soldes négatifs et contrôle des licences financières.
- Pouvoirs respectifs des rôles, délégation, décisions obligatoires et conflits d’intérêts entre les cinq clubs et la MFA.
- Dates d’effet des changements de format, gestion des créations, fusions et disparitions de clubs en cours de saison.
- Périmètre des archives, durée de conservation des événements détaillés et des positions 2D, sans supprimer les historiques exigés.
- Conditions exactes d’initialisation officielle et paramètres de performance cibles.

Ces points sont des questions à résoudre, pas des règles déjà approuvées. Ne pas bloquer toute la conception pour une décision qui ne concerne qu’un module ultérieur : identifier sa date limite de validation.

## 128. Première mission : audit uniquement

Analyser les 23 parties. Livrer un audit des contradictions restantes, un registre des décisions à valider, une architecture argumentée, l’arborescence proposée, le modèle de données et ses relations, les dépendances entre modules, la stratégie de simulation, de sauvegarde et de performance, la feuille de route par versions, les critères d’acceptation, les risques et une estimation réaliste de complexité. Proposer précisément la première version et ses tests. Distinguer les hypothèses des exigences officielles. Ne pas écrire de code ni créer de projet avant mon accord explicite.

---

# OBJECTIF FINAL

Construire une application Windows de simulation et de gestion footballistique permettant de vivre et de contrôler un univers complet à partir de juillet 2027, de le faire évoluer pendant plusieurs générations et de conserver une histoire détaillée de toutes les saisons.

L'utilisateur doit pouvoir passer d'un rôle institutionnel à un rôle de président, de joueur ou d'observateur, tout en conservant un monde unique et cohérent.

Chaque saison doit apporter de nouveaux événements, de nouvelles carrières, de nouveaux champions, de nouveaux records et de nouvelles histoires.

**Le logiciel final doit être un véritable monde de football simulé, pas simplement un jeu dans lequel on enchaîne des matchs.**