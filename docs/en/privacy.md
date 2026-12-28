# Privacy

Where does your voice go? **Nowhere.**

- Recognition runs entirely on your device (TinyASR, CPU).
- The only default network activity is the one-time model download
  (36.6–46.3 MB depending on the pack; 36.6 MB for fa/en) from
  Hugging Face, verified by SHA-256.
  After that, AvaType works fully offline.
- No account, no cloud, no API key, no subscription, no telemetry,
  no analytics, no ads.
- Recordings are held in memory during dictation and are **not**
  persisted by default.
- Settings, custom dictionary and transcription history are local
  JSON files you can inspect and delete. History can be turned off
  and cleared in the app.
- Permissions are requested only for what they do: microphone for
  dictation, accessibility (macOS) for text insertion, full access
  (iOS keyboard) for the App Group text handoff.
