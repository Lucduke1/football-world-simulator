# Consignes de reprise

1. Lire `docs/HANDOVER.md` puis `docs/PROGRESS.md`, inspecter `git log` et `git status`, vérifier l'état réel du code (`cargo test`).
2. Le cahier des charges est `docs/SPECIFICATIONS.md` (V1.1), modifié par `docs/AMENDEMENTS.md`. Les règles métier explicites priment. En cas de contradiction : demander, ne pas trancher.
3. Décisions de l'utilisateur : `docs/DECISIONS.md`. Ne jamais inventer une règle d'univers ni une donnée officielle.
4. Ne jamais déclarer un test, un build ou une capture qui n'a pas été réellement exécuté.
5. Le moteur (`fws-engine`, à venir) n'a aucune entrée-sortie, aucune horloge, aucun aléa global ; aucune itération sur une structure non ordonnée.
6. Les valeurs figées de `fws-rng` ne se modifient jamais pour faire passer un test.
7. Ne pas modifier de fichier hors du projet, ne pas publier le dépôt sans accord.
8. Fin de session ou interruption : mettre à jour `HANDOVER.md` et `PROGRESS.md`.

Audit de conception (mission 1) : https://claude.ai/artifact/BsNnvS7PVo3o6u6XzSBbtK
