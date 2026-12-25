# Amendements au cahier des charges V1.1

Le cahier des charges reste `SPECIFICATIONS.md`. Les décisions ci-dessous, prises par l'utilisateur, le modifient.
Source détaillée : `DOSSIER_PYRAMIDE_MIREVA.md` (dossier de transmission fourni le 2026-12-25).

| Date | Section modifiée | Ancienne règle | Nouvelle règle |
| --- | --- | --- | --- |
| 2026-12-25 | §12 Pyramide | 256 clubs, 14 groupes | 512 clubs en 9 niveaux : 20 / 20 / 2×20 / 3×16 / 4×16 / 4×16 / 4×16 / 4×16 / 8×16 |
| 2026-12-25 | §14, §15 Montées, descentes, barrages | à définir (D-03, D-04) | dossier, sections 3 et 4 ; montées = descentes sur chaque liaison ; Régional III sans relégation |
| 2026-12-25 | §18 Coupe nationale | 256 clubs, 7 tours aller-retour + finale, 509 matchs | les 512 clubs : 8 tours aller-retour + finale unique, 1 021 matchs |
| 2026-12-25 | §18 Départage de la coupe et des barrages (D-06) | à définir | aller-retour ; prolongation après le retour, puis tirs au but ; pas de buts à l'extérieur ; le mieux classé reçoit au retour |
| 2026-12-25 | §13 Groupes | répartition automatique | les clubs restants gardent leur groupe ; les arrivants sont tirés au sort entre les places libres |
| 2026-12-25 | D-28 Données officielles | divisions 1 à 4 = 88 clubs | divisions 1 à 4 = 128 clubs fournis ; divisions 5 à 9 = 384 clubs générés |
| 2026-12-25 | §34 Jeunes, centres de formation (prévu pour la V0.8) | 3 jeunes de 16 à 18 ans ajoutés chaque saison directement à l'effectif professionnel | voir « Centres de formation » ci-dessous |
| 2026-12-25 | D-07 Pyramide étanche 6/7 | niveaux 7 à 9 étanches | sans objet : la nouvelle pyramide relie tous les niveaux |

## Centres de formation (amendement du 2026-12-25, prévu pour la V0.8)

Décision de l'utilisateur :

1. Chaque club possède un **centre de formation** avec deux équipes : **U19** et **U17**.
2. Les joueurs du centre ont **de 14 à 19 ans** : U17 jusqu'à 16 ans, U19 de 17 à 19 ans (âges au début de la saison, 1er juillet).
3. **À chaque saison, chaque centre accueille de 3 à 6 nouveaux joueurs**, générés et marqués comme tels.
4. Le centre est généré à la création du monde pour les 512 clubs, avec un effectif initial dans chaque équipe.
5. Le jeu de 3 jeunes par saison ajoutés à l'équipe première (V0.4 à V0.7) est remplacé par ce système.

Points à décider avant le développement (rien n'est fixé sans accord) :

- D-38 : niveau des jeunes (GEN et potentiel) selon la division du club et la qualité du centre ;
- D-39 : taille initiale des équipes U19 et U17 ;
- D-40 : passage en équipe première (choix du président, contrat professionnel, âge maximal au centre) et devenir d'un joueur de plus de 19 ans non promu ;
- D-41 : les U19 et U17 jouent-ils des matchs (championnats ou coupes de jeunes), ou progressent-ils seulement à l'entraînement ;
- D-42 : qualité du centre de formation (note, investissement, lien avec le personnel du club).

## Points ouverts

- Pyramide : le fichier « Miréva - Osiris » (mission du 2026-12-25) place 8 groupes en National III et 4 en Régional III ;
  le dossier de transmission et le logiciel placent 4 groupes en National III et 8 en Régional III. Total identique (512 clubs) ; à trancher par l'utilisateur.


Le dossier indique « 30 groupes » dans sa ligne de total, alors que son tableau détaillé en donne 31
(1 + 1 + 2 + 3 + 4 + 4 + 4 + 4 + 8). Le logiciel suit le tableau détaillé, explicite, en attendant la confirmation de l'utilisateur.
