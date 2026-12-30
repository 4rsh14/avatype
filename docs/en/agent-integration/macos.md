# avatype-agent on macOS

Status: CI-built (arm64 + x86_64), ad-hoc signed, not notarized,
not physically tested by the maintainer. Published in 0.5.0 —
download the release archive or build from source.

```sh
# From the published 0.5.0+ release
tar -xzf AvaType-Agent-<version>-macos-arm64.tar.gz   # or -macos-x86_64
install -Dm755 avatype-agent ~/.local/bin/avatype-agent
# verify first: shasum -a 256 -c SHA256SUMS.txt  (your file's line)
# Gatekeeper: ad-hoc signed, not notarized; if blocked:
xattr -d com.apple.quarantine ~/.local/bin/avatype-agent
```

Setup and test:

```sh
avatype-agent --version
avatype-agent models download en-fa
avatype-agent doctor
```

MCP client config: see [README.md](README.md#7-mcp-usage) with an
absolute command path. Optional: `brew install ffmpeg` for non-WAV
media transcription. No admin rights needed. Uninstall: remove the
binary and the config/model directories printed by `doctor`.
