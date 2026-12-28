# Dépannage

**Le téléchargement du modèle échoue**
Vérifiez la connexion et réessayez — les téléchargements reprennent là où ils se sont arrêtés et sont vérifiés par somme de contrôle. Derrière un proxy, définissez `HTTPS_PROXY`. Alternative hors ligne : copiez les fichiers `.gz` depuis `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` sur une autre machine et installez-les localement ; les sommes de contrôle dans `models/manifest.json` doivent correspondre.

**`avatype doctor` dit MISSING**
Lancez `avatype download-model`. Le répertoire de modèles qu'il affiche est l'endroit où les fichiers doivent se trouver (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Le raccourci ne fait rien sous Linux**
Vous êtes probablement sous Wayland. Liez un raccourci du compositeur à `avatype-desktop --toggle`. Sous X11, vérifiez que rien d'autre ne possède Alt+Space.

**Le texte n'est pas inséré**
Certaines applications/compositeurs bloquent la saisie synthétique. AvaType retombe sur presse-papiers + collage ; si cela aussi est bloqué, copiez depuis la fenêtre de l'application ou l'historique. Sous macOS, accordez l'autorisation d'accessibilité.

**Mauvaise langue en mode auto**
Les clips très courts sont difficiles à identifier. Prononcez une phrase complète, ou choisissez explicitement فارسی / English.

**Le clavier Android n'apparaît pas**
Activez AvaType dans Paramètres → Langues et saisie → Clavier à l'écran, puis changez de clavier avec la touche globe. Ouvrez d'abord l'application AvaType une fois pour que le modèle se télécharge.

**Le clavier iOS ne peut pas enregistrer**
Exact — Apple n'autorise pas les extensions clavier à utiliser le microphone. Enregistrez dans l'application AvaType, puis insérez depuis le clavier. Activez « Autoriser l'accès complet » pour que le transfert fonctionne.

_Cette traduction est une traduction initiale/automatique ; les améliorations sont les bienvenues._
