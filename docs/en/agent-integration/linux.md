# avatype-agent on Linux

Status: implemented (dev-host tested). 0.5.0 unpublished — build
from source today; release archive appears with 0.5.0.

```sh
# From source (today)
git clone https://github.com/4rsh14/avatype && cd avatype
cargo build --release -p avatype-agent
install -Dm755 target/release/avatype-agent ~/.local/bin/avatype-agent

# From a published 0.5.0+ release (when it exists)
tar -xzf AvaType-Agent-<version>-linux-x86_64.tar.gz
install -Dm755 avatype-agent ~/.local/bin/avatype-agent
# verify first: sha256sum -c SHA256SUMS.txt --ignore-missing
```

Setup and test:

```sh
avatype-agent --version
avatype-agent models download en-fa
avatype-agent doctor
avatype-agent transcribe sample.wav --language auto --json
```

MCP client config: see [README.md](README.md#7-mcp-usage) with
`"command": "/home/<you>/.local/bin/avatype-agent"`.
Optional: `sudo pacman -S ffmpeg` (Arch) / `sudo apt install ffmpeg`
for non-WAV media transcription. No admin rights are needed for
the agent itself. Uninstall: remove the binary and the config/
model directories printed by `avatype-agent doctor`.
