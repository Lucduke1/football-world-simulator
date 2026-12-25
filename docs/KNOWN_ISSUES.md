# Problèmes connus

| Date | Problème | Effet | Suite |
| --- | --- | --- | --- |
| 2026-12-25 | Installateur, lancement hors ligne et désinstallation non testés sous Windows | Non vérifié | À faire sur le PC de référence |
| 2026-12-25 | Captures 1280×720, 2560×1440, 3840×2160 non faites | Non vérifié | À faire si l'écran le permet, sinon noté « non testé » |
| 2026-12-25 | La coupure pendant une migration est simulée dans le processus | Seule la coupure pendant l'écriture est testée réellement | Test par processus tué pendant une migration en V0.3 |
| 2026-12-25 | Le rôle choisi dans la barre supérieure n'est pas mémorisé | Retour à « Observateur » au redémarrage | Profils et rôle persistant en V0.22 |
| 2026-12-25 | Le transfert de fichiers vers le PC a modifié les 3 icônes PNG | Restaurées avec `git restore` | Livraisons suivantes par bundle Git uniquement |
