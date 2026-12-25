# Problèmes connus

| Date | Problème | Effet | Suite |
| --- | --- | --- | --- |
| 2026-12-25 | L'exécutable Windows et l'installateur n'ont pas encore été construits | Non vérifié sous Windows | À faire sur le PC de référence (README) |
| 2026-12-25 | La coupure pendant migration est simulée dans le processus | Un arrêt brutal réel n'est pas encore testé | Test manuel V0.1, puis test automatisé par processus enfant en V0.2 |
| 2026-12-25 | Les horodatages du journal sont en secondes Unix (`unix:…`) | Lisibles par machine, pas encore par l'utilisateur | Format de date lisible en V0.2 |
| 2026-12-25 | Le rôle choisi dans la barre supérieure n'est pas mémorisé | Retour à « Observateur » au redémarrage | Profils et rôle persistant en V0.22 |
