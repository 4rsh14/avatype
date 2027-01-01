# AvaType · آواتایپ — Speak. It types.

AvaType is a free, open-source (Apache-2.0), offline-first voice-typing app in
73 languages, with Persian as a first-class language. Speech recognition runs
entirely on your device: no account, no cloud, no telemetry, no API key, no
word cap. Current published release: **v0.5.9** for Linux, Windows, macOS,
Android and iOS.

- Project page: https://4rsh14.github.io/avatype/
- Source code: https://github.com/4rsh14/avatype
- Downloads: https://github.com/4rsh14/avatype/releases
- Author: Arshia (4rsh14), https://4rsh14.github.io/

## What it does

- **Offline voice typing** in 73 languages. Language models are downloaded
  once (SHA-256 verified), then everything works with no network. Your voice
  never leaves your device.
- **MCP server for AI agents**: AvaType ships `avatype-agent`, an MCP server
  over stdio. Connect it to Claude, Cursor, VS Code or any MCP client and the
  agent can call AvaType tools itself — transcribe recordings, generate
  subtitles for a film, translate speech — all locally.
- **Subtitle generation**: measured on a desktop CPU only, offline, AvaType
  v0.5.9 subtitled a 2-hour-6-minute film in 30.7 seconds, about 246× faster
  than realtime, producing 1,850 subtitle cues. Full method, per-version
  tables (0.5.2–0.5.9), accuracy vs a Persian reference and honest caveats:
  https://4rsh14.github.io/avatype/articles/subtitle-benchmark.html
  (source data: https://4rsh14.github.io/avatype/articles/subtitle-benchmark-data.json)
- **Persian ⇄ English speech translation**: speak Persian, type English — or
  speak English, type Persian — fully on-device with optional Bergamot models
  (~15 MB per direction), measured ~175 ms per sentence.

## FAQ

**Is AvaType free?** Yes — free and open source under Apache-2.0, no account,
no API key, no subscription, no word cap.

**Does it work offline? Where does my voice go?** Yes. Recognition runs
entirely on-device; your voice never leaves it. No cloud, no telemetry.

**Which languages and platforms?** Voice typing in 73 languages on Linux,
Windows, macOS, Android and iOS. Persian is a first-class language.

**How do AI agents use it?** Through the `avatype-agent` MCP server: the
agent calls transcription, subtitle and translation tools itself, locally.

**How fast is subtitle generation?** A 2h6m film in 30.7 s (v0.5.9, CPU only,
offline, ~246× realtime). See the benchmark article for method and caveats.

## Articles

- [Articles index](https://4rsh14.github.io/avatype/articles/)
- [Subtitling a 2h6m film through MCP: AvaType 0.5.2 → 0.5.9](https://4rsh14.github.io/avatype/articles/subtitle-benchmark.html)
