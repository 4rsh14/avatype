# Fehlerbehebung

**Modelldownload schlägt fehl**
Prüfen Sie die Verbindung und versuchen Sie es erneut — Downloads werden dort fortgesetzt, wo sie gestoppt wurden, und sind prüfsummenverifiziert. Hinter einem Proxy setzen Sie `HTTPS_PROXY`. Offline-Alternative: Kopieren Sie die `.gz`-Dateien von `huggingface.co/TelegramMessenger/TinyASR/tree/main/models` auf einen anderen Rechner und installieren Sie sie lokal; die Prüfsummen in `models/manifest.json` müssen übereinstimmen.

**`avatype doctor` sagt MISSING**
Führen Sie `avatype download-model` aus. Das Modellverzeichnis, das es ausgibt, ist der Ort, an dem die Dateien liegen müssen (`en-fa.tzf`, `silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`).

**Kürzel tut unter Linux nichts**
Sie sind wahrscheinlich unter Wayland. Binden Sie ein Compositor-Kürzel an `avatype-desktop --toggle`. Prüfen Sie unter X11, dass nichts anderes Alt+Space besitzt.

**Text wird nicht eingefügt**
Manche Apps/Compositoren blockieren synthetische Eingaben. AvaType fällt auf Zwischenablage + Einfügen zurück; wenn auch das blockiert ist, kopieren Sie aus dem App-Fenster oder dem Verlauf. Erteilen Sie unter macOS die Barrierefreiheitsberechtigung.

**Falsche Sprache im Auto-Modus**
Sehr kurze Clips sind schwer zu identifizieren. Sprechen Sie einen vollständigen Satz oder wählen Sie ausdrücklich فارسی / English.

**Android-Tastatur erscheint nicht**
Aktivieren Sie AvaType unter Einstellungen → Sprachen & Eingabe → Bildschirmtastatur und wechseln Sie dann mit der Globustaste die Tastatur. Öffnen Sie zuerst einmal die AvaType-App, damit das Modell heruntergeladen wird.

**iOS-Tastatur kann nicht aufnehmen**
Richtig — Apple erlaubt Tastaturerweiterungen nicht, das Mikrofon zu verwenden. Nehmen Sie in der AvaType-App auf und fügen Sie dann über die Tastatur ein. Aktivieren Sie „Vollen Zugriff erlauben“, damit die Übergabe funktioniert.

_Diese Übersetzung ist eine vorläufige/maschinelle Übersetzung; Verbesserungen sind willkommen._
