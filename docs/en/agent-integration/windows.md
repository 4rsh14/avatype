# avatype-agent on Windows

Status: CI-built, not physically tested by the maintainer.
Published in 0.5.0 — download the release archive or build
from source. The binary is unsigned (SmartScreen may warn;
verify SHA-256 against the release `SHA256SUMS.txt` first).

```powershell
# From the published 0.5.0+ release
Expand-Archive AvaType-Agent-<version>-windows-x86_64.zip
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\AvaType"
Copy-Item avatype-agent.exe "$env:LOCALAPPDATA\AvaType\"
# verify first: Get-FileHash .\AvaType-Agent-<version>-windows-x86_64.zip
```

Setup and test (PowerShell):

```powershell
& "$env:LOCALAPPDATA\AvaType\avatype-agent.exe" --version
& "$env:LOCALAPPDATA\AvaType\avatype-agent.exe" models download en-fa
& "$env:LOCALAPPDATA\AvaType\avatype-agent.exe" doctor
```

MCP client config: see [README.md](README.md#7-mcp-usage); use the
absolute path with escaped backslashes in JSON. Optional FFmpeg on
`PATH` enables non-WAV media transcription. No admin rights needed.
Uninstall: delete the folder and the config/model directories
printed by `doctor`.
