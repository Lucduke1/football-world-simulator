**DOSSIER DE TRANSMISSION  
SIMULATEUR DE FOOTBALL DE MIRÉVA**

*Cahier des charges initial • Pyramide, règlements sportifs et données
de départ*

# 1. Objet du dossier

Ce document rassemble les décisions validées pour construire la pyramide
nationale de Miréva et préparer les données initiales du simulateur. Il
doit servir de référence de conception. Les règles explicitement
indiquées comme validées ne doivent pas être modifiées sans validation
de l'utilisateur. Les éléments signalés comme à définir restent
configurables et ne doivent pas être inventés silencieusement.

Le monde démarre le 1er juillet 2027, pour la saison 2027/2028. Le jeu
est destiné à une application de bureau Windows, utilisable hors ligne
après installation. La simulation ne progresse pas lorsque l'application
est fermée.

# 2. Pyramide nationale validée

| Niveau | Division        | Répartition     | Clubs   |
|--------|-----------------|-----------------|---------|
| 1      | King's League   | 1 groupe de 20  | 20      |
| 2      | Prince's League | 1 groupe de 20  | 20      |
| 3      | Pro League      | 2 groupes de 20 | 40      |
| 4      | National        | 3 groupes de 16 | 48      |
| 5      | National II     | 4 groupes de 16 | 64      |
| 6      | National III    | 4 groupes de 16 | 64      |
| 7      | Régional        | 4 groupes de 16 | 64      |
| 8      | Régional II     | 4 groupes de 16 | 64      |
| 9      | Régional III    | 8 groupes de 16 | 128     |
|        | **TOTAL**       | **30 groupes**  | **512** |

Contraintes structurelles : 512 clubs au total ; maximum 20 clubs par
groupe ; groupes de 16 ou 20 uniquement dans la structure initiale ; 9
niveaux ; 30 groupes. Les divisions 1 à 4 contiennent 128 clubs
officiels fournis par l'utilisateur. Les divisions 5 à 9 contiennent 384
clubs générés automatiquement par le jeu.

# 3. Règles de promotion et de relégation

Les nombres de montées et de descentes entre deux divisions adjacentes
doivent être strictement égaux afin de conserver les effectifs et la
structure des groupes d'une saison à l'autre.

## King's League ↔ Prince's League

King's League : les 18e, 19e et 20e sont relégués. Prince's League : le
1er monte directement. Les clubs classés 2e à 5e disputent deux
demi-finales aller-retour (2e contre 5e ; 3e contre 4e). Les deux
vainqueurs montent. Total : 3 montées et 3 descentes.

## Prince's League ↔ Pro League

Prince's League : les 18e, 19e et 20e sont relégués. Pro League : les
champions des groupes A et B montent directement ; les deux deuxièmes
disputent un barrage aller-retour pour la troisième place. Total : 3
montées et 3 descentes.

## Pro League ↔ National

Pro League : les 19e et 20e de chacun des deux groupes sont relégués,
soit 4 clubs. National : les trois champions de groupe montent
directement ; le meilleur des trois deuxièmes monte également, soit 4
clubs.

## National ↔ National II

National : les 15e et 16e de chacun des trois groupes sont relégués,
soit 6 clubs. National II : les quatre champions montent directement.
Les quatre deuxièmes disputent deux demi-finales aller-retour ; les deux
vainqueurs montent. Total : 6 montées et 6 descentes.

## National II ↔ National III

National II : les 15e et 16e de chacun des quatre groupes sont relégués,
soit 8 clubs. National III : les deux premiers de chacun des quatre
groupes montent directement, soit 8 clubs.

## National III ↔ Régional

National III : les 15e et 16e de chacun des quatre groupes sont
relégués, soit 8 clubs. Régional : les deux premiers de chacun des
quatre groupes montent directement, soit 8 clubs.

## Régional ↔ Régional II

Régional : les 15e et 16e de chacun des quatre groupes sont relégués,
soit 8 clubs. Régional II : les deux premiers de chacun des quatre
groupes montent directement, soit 8 clubs.

## Régional II ↔ Régional III

Régional II : les 15e et 16e de chacun des quatre groupes sont relégués,
soit 8 clubs. Régional III : le premier de chacun des huit groupes monte
directement, soit 8 clubs.

# 4. Règlement des barrages

Tous les barrages sportifs se jouent en deux matchs, aller et retour. Le
match retour se joue chez le club le mieux classé en championnat. Pour
les confrontations entre clubs issus de groupes différents, le
classement comparatif défini ci-dessous sert à déterminer le club qui
reçoit au retour.

En cas d'égalité sur l'ensemble des deux matchs : prolongation à l'issue
du match retour, puis séance de tirs au but si l'égalité persiste. La
règle des buts à l'extérieur ne s'applique pas.

## Barrages de Prince's League pour accéder à King's League

Demi-finale 1 : 2e contre 5e. Demi-finale 2 : 3e contre 4e. Les deux
vainqueurs sont promus. Le 1er est promu directement. Pas de finale
supplémentaire.

## Barrage de Pro League pour accéder à Prince's League

Le 2e du groupe A affronte le 2e du groupe B. Le vainqueur est promu. Le
club qui reçoit au match retour est déterminé par le meilleur bilan de
groupe selon les critères comparatifs communs.

## Barrages de National II pour accéder à National

Les quatre deuxièmes sont classés comparativement. Demi-finale 1 :
meilleur deuxième contre quatrième deuxième. Demi-finale 2 : deuxième
meilleur deuxième contre troisième meilleur deuxième. Les deux
vainqueurs sont promus. Le mieux classé reçoit au retour.

## Classement comparatif des équipes de groupes différents

Pour comparer des équipes ayant joué dans des groupes différents,
utiliser dans cet ordre : 1) points par match ; 2) différence de buts
par match ; 3) buts marqués par match ; 4) nombre de victoires par match
; 5) classement fair-play ; 6) tirage au sort. Les ratios par match
évitent de favoriser un groupe ayant disputé davantage de rencontres.

## Meilleur deuxième de National

Les trois deuxièmes de National sont comparés selon les mêmes critères.
Le meilleur deuxième est promu directement ; il ne s'agit pas d'un
barrage.

# 5. Dernier niveau

Régional III est le dernier échelon de la pyramide pour le moment. Aucun
club n'est relégué sous ce niveau. Les clubs classés derniers restent
dans leur division et leur groupe la saison suivante. Il n'existe pas
encore de divisions départementales.

# 6. Génération automatique des divisions 5 à 9

Le jeu génère 384 clubs pour les niveaux 5 à 9, en respectant exactement
les effectifs et groupes du tableau de pyramide. Chaque club généré doit
posséder au minimum un nom, une ville, une identité visuelle temporaire,
un stade et une capacité, un effectif cohérent, un entraîneur, une
réputation, un budget et un palmarès initial éventuellement vide. Les
joueurs doivent avoir des noms cohérents avec leur nationalité.

La répartition géographique des clubs entre groupes doit être
automatique et cohérente. Les groupes peuvent être nommés A, B, C, etc.
Le jeu doit conserver la répartition des groupes d'une saison à l'autre,
sauf décision explicite de la MFA ou modification autorisée par
l'utilisateur.

# 7. Données de départ à fournir

## Clubs (128 clubs des niveaux 1 à 4)

Données recommandées : identifiant unique, nom du club, division,
groupe, ville, nom du stade, capacité du stade, palmarès, logo (chemin
ou nom de fichier), couleurs du club, surnom et notes. Les champs non
connus peuvent rester vides. Ne pas inventer les informations
manquantes.

## Joueurs

Données recommandées : identifiant unique, nom complet, date de
naissance, nationalité, poste principal, poste secondaire, pied fort,
club actuel, GEN, potentiel et attributs si disponibles. Les attributs
doivent pouvoir être importés sans imposer un format si celui-ci n'est
pas encore défini : Claude doit d'abord analyser les colonnes et
proposer une correspondance.

Si les données d'effectif sont incomplètes, le jeu doit pouvoir
compléter les effectifs après importation, sans écraser les joueurs
fournis. Les doublons potentiels doivent être signalés avant validation
de l'import.

# 8. Importation et validation

- Accepter Excel, CSV, export Google Sheets et texte brut, même si les
  fichiers sont incomplets ou désordonnés.

- Analyser les colonnes et proposer une correspondance entre colonnes
  reçues et champs du jeu.

- Afficher un aperçu des données reconnues, des champs manquants, des
  erreurs et des doublons potentiels.

- Ne jamais écraser silencieusement une donnée existante.

- Permettre à l'utilisateur de confirmer l'importation après validation.

- Conserver les fichiers sources et un journal des
  modifications/importations.

- Accepter des fichiers séparés pour les clubs, joueurs, stades, logos
  et autres données.

# 9. Principes techniques et de simulation déjà retenus

- Application de bureau Windows, utilisable hors ligne après
  installation.

- Démarrage du monde au 1er juillet 2027, saison 2027/2028.

- Simulation manuelle : aucun temps ne passe lorsque l'application est
  fermée.

- Architecture modulaire ; éviter un fichier monolithique.

- Interface moderne, épurée, sombre par défaut et en français au
  lancement.

- Sauvegarde automatique après chaque avancée temporelle.

- Historique détaillé des saisons, résultats, statistiques, transferts
  et événements.

- Les actions irréversibles doivent demander confirmation.

- Les contrôles affichés doivent être fonctionnels ; pas de boutons
  fictifs.

- Les règles de compétition et les formats doivent être configurables
  par la MFA, sans changement automatique.

- Ne pas réduire silencieusement la profondeur de simulation pour des
  raisons de performance ; prévenir l'utilisateur et lui demander son
  accord.

# 10. Éléments restant à définir

- Calendrier exact de chaque division et nombre de journées.

- Règles de départage au classement à l'intérieur d'un même groupe.

- Nombre de remplaçants, nombre de changements et règles de prolongation
  pour les compétitions concernées.

- Composition détaillée des effectifs générés et échelle de
  GEN/potentiel.

- Formules de progression, valeur marchande, finances et simulation des
  matchs.

- Répartition géographique initiale précise des clubs dans les groupes.

- Nombre de joueurs et niveau de détail attendu pour chaque club
  importé.

Ces éléments doivent être proposés à l'utilisateur pour validation. Ils
ne doivent pas être présentés comme des décisions déjà prises.

# 11. Consigne générale à Claude

Commence par analyser ce cahier des charges et les fichiers fournis.
Vérifie la cohérence des données et des effectifs. Signale toute
contradiction avant de générer ou modifier les données. Implémente la
pyramide et ses règles dans un module de compétition testable. Fournis
des tests automatisés prouvant que les effectifs restent constants après
chaque saison et que le nombre de montées est toujours égal au nombre de
descentes pour chaque liaison. Ne commence pas à inventer les formules
sportives ou économiques encore non validées : propose-les séparément.
