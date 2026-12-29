# AvaType installer (Windows) — download, verify SHA-256, install.
#
# Preferred usage is download-then-run so you can inspect this
# script first (see docs/en/install.md). It downloads the matching
# artifact AND SHA256SUMS.txt from the GitHub Release and refuses
# to install anything whose checksum does not verify.
#
# Usage:
#   .\install.ps1 [-Version X.Y.Z] [-Agent] [-Format exe|msi]
#                 [-Prefix DIR] [-DryRun]
# -Agent needs a release containing agent archives (0.5.0+);
# older releases report that honestly instead of inventing a link.
# Test overrides: $env:AVATYPE_INSTALL_FIXTURE_DIR (local dir
# standing in for the release download area; no network then).
[CmdletBinding()]
param(
    [string]$Version = "",
    [switch]$Agent,
    [ValidateSet("exe", "msi")][string]$Format = "exe",
    [string]$Prefix = "$env:LOCALAPPDATA\AvaType",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
$Repo = "4rsh14/avatype"

if (-not $Version) {
    if ($DryRun) {
        $Version = "<latest published>"
    } elseif ($env:AVATYPE_INSTALL_FIXTURE_DIR) {
        throw "-Version is required with AVATYPE_INSTALL_FIXTURE_DIR"
    } else {
        $rel = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest"
        $Version = $rel.tag_name.TrimStart("v")
    }
}

$Desktop = if ($Format -eq "msi") {
    "AvaType-$Version-windows-x86_64.msi"
} else {
    "AvaType-$Version-windows-x86_64-setup.exe"
}
$AgentFile = "AvaType-Agent-$Version-windows-x86_64.zip"
$Base = "https://github.com/$Repo/releases/download/v$Version"

Write-Host "AvaType installer plan:"
Write-Host "  os/arch : windows/x86_64"
Write-Host "  version : $Version"
Write-Host "  desktop : $Desktop"
if ($Agent) { Write-Host "  agent   : $AgentFile" }
Write-Host "  source  : $Base/ (+ SHA256SUMS.txt, verified before install)"
Write-Host "  prefix  : $Prefix"
if ($DryRun) {
    Write-Host "dry-run: nothing downloaded or installed."
    exit 0
}

$Work = Join-Path ([IO.Path]::GetTempPath()) ("avatype-install-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force $Work | Out-Null
try {
    function Fetch([string]$Name) {
        $dest = Join-Path $Work $Name
        if ($env:AVATYPE_INSTALL_FIXTURE_DIR) {
            Copy-Item (Join-Path $env:AVATYPE_INSTALL_FIXTURE_DIR $Name) $dest
        } else {
            Invoke-WebRequest "$Base/$Name" -OutFile $dest
        }
        return $dest
    }
    function Verify([string]$Name) {
        $sums = Get-Content (Join-Path $Work "SHA256SUMS.txt")
        $line = $sums | Where-Object { $_ -match "\s\*?$([regex]::Escape($Name))$" } | Select-Object -First 1
        if (-not $line) {
            if ($Name -eq $AgentFile) {
                throw "$Name is not in release v$Version. Agent archives ship from 0.5.0."
            }
            throw "$Name is not listed in SHA256SUMS.txt of release v$Version."
        }
        $expected = ($line -split "\s+")[0].ToLower()
        $actual = (Get-FileHash (Join-Path $Work $Name) -Algorithm SHA256).Hash.ToLower()
        if ($actual -ne $expected) {
            throw "SHA-256 mismatch for $Name (expected $expected, got $actual). Refusing to install."
        }
        Write-Host "verified SHA-256: $Name"
    }

    Fetch "SHA256SUMS.txt" | Out-Null
    Fetch $Desktop | Out-Null
    Verify $Desktop
    if ($Agent) {
        Fetch $AgentFile | Out-Null
        Verify $AgentFile
    }

    # Desktop: run the verified installer. Builds are unsigned;
    # expect a SmartScreen prompt (More info -> Run anyway).
    Write-Host "Launching verified installer (unsigned build; SmartScreen may warn)..."
    if ($Format -eq "msi") {
        Start-Process msiexec.exe -ArgumentList "/i", (Join-Path $Work $Desktop) -Wait
    } else {
        Start-Process (Join-Path $Work $Desktop) -Wait
    }

    if ($Agent) {
        New-Item -ItemType Directory -Force $Prefix | Out-Null
        Expand-Archive (Join-Path $Work $AgentFile) -DestinationPath $Work -Force
        $bin = Get-ChildItem $Work -Recurse -Filter "avatype-agent.exe" | Select-Object -First 1
        if (-not $bin) { throw "avatype-agent.exe not found inside $AgentFile" }
        Copy-Item $bin.FullName (Join-Path $Prefix "avatype-agent.exe") -Force
        Write-Host "installed: $Prefix\avatype-agent.exe"
        & (Join-Path $Prefix "avatype-agent.exe") --version
        Write-Host "MCP config example: docs/en/agent-integration/README.md"
    }
    Write-Host "done. AvaType $Version (windows/x86_64)."
} finally {
    Remove-Item -Recurse -Force $Work -ErrorAction SilentlyContinue
}
