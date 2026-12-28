# Confidentialité

Où va votre voix ? **Nulle part.**

- La reconnaissance s'exécute entièrement sur votre appareil (TinyASR, CPU).
- La seule activité réseau par défaut est le téléchargement unique du modèle (36,6 Mo pour fa/en) depuis Hugging Face, vérifié par SHA-256. Après cela, AvaType fonctionne entièrement hors ligne.
- Aucun compte, aucun cloud, aucune clé d'API, aucun abonnement, aucune télémétrie, aucune analytique, aucune publicité.
- Les enregistrements sont conservés en mémoire pendant la dictée et ne sont **pas** persistés par défaut.
- Les paramètres, le dictionnaire personnalisé et l'historique de transcription sont des fichiers JSON locaux que vous pouvez inspecter et supprimer. L'historique peut être désactivé et effacé dans l'application.
- Les autorisations ne sont demandées que pour ce qu'elles font : microphone pour la dictée, accessibilité (macOS) pour l'insertion de texte, accès complet (clavier iOS) pour le transfert de texte via l'App Group.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
