#requires -Version 5.1
<#
.SYNOPSIS
    Updates the GEEZA application version in every place it is hard-coded.

.DESCRIPTION
    Reads the current version from package.json and rewrites it in:
    package.json, package-lock.json, src-tauri/Cargo.toml,
    src-tauri/tauri.conf.json, src/components/sheets/SettingsView.tsx, README.md.

    Run without -Version to automatically bump the patch component.

.EXAMPLE
    .\bump_version.ps1 0.2.0-alpha

.EXAMPLE
    .\bump_version.ps1 -Bump minor

.EXAMPLE
    .\bump_version.ps1 1.0.0 -DryRun
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [string]$Version,

    [ValidateSet('major', 'minor', 'patch')]
    [string]$Bump = 'patch',

    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$root = if ($PSScriptRoot) { $PSScriptRoot } else { (Get-Location).Path }

function Get-FullPath([string]$relativePath) {
    return Join-Path $root $relativePath
}

function Read-Source([string]$relativePath) {
    $full = Get-FullPath $relativePath
    if (-not (Test-Path -LiteralPath $full)) {
        throw "File not found: $relativePath"
    }

    $bytes = [System.IO.File]::ReadAllBytes($full)
    if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF) {
        return [pscustomobject]@{
            Text     = [System.Text.Encoding]::UTF8.GetString($bytes, 3, $bytes.Length - 3)
            Encoding = New-Object System.Text.UTF8Encoding($true)
        }
    }
    $strictUtf8 = New-Object System.Text.UTF8Encoding($false, $true)
    try {
        return [pscustomobject]@{
            Text     = $strictUtf8.GetString($bytes)
            Encoding = New-Object System.Text.UTF8Encoding($false)
        }
    } catch [System.Text.DecoderFallbackException] {
        return [pscustomobject]@{
            Text     = [System.Text.Encoding]::Default.GetString($bytes)
            Encoding = [System.Text.Encoding]::Default
        }
    }
}

function Write-Source([string]$relativePath, $source, [string]$text) {
    [System.IO.File]::WriteAllText((Get-FullPath $relativePath), $text, $source.Encoding)
}

$versionFile = 'package.json'
$currentMatch = [regex]::Match((Read-Source $versionFile).Text, '"version"\s*:\s*"([^"]+)"')
if (-not $currentMatch.Success) {
    throw "Could not read the current version from $versionFile"
}
$currentVersion = $currentMatch.Groups[1].Value

if ([string]::IsNullOrWhiteSpace($Version)) {
    $clean = $currentVersion.TrimStart('v', 'V')
    if ($clean -notmatch '^(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+)(?<suffix>.*)$') {
        throw "Current version '$currentVersion' is not semver-like. Pass an explicit version."
    }

    $major = [int]$Matches.major
    $minor = [int]$Matches.minor
    $patch = [int]$Matches.patch
    $suffix = $Matches.suffix

    switch ($Bump) {
        'major' { $major++; $minor = 0; $patch = 0 }
        'minor' { $minor++; $patch = 0 }
        'patch' { $patch++ }
    }

    $Version = "$major.$minor.$patch$suffix"
    Write-Host "No version given. Bumping $Bump`: $currentVersion -> $Version" -ForegroundColor Cyan
}

$Version = $Version.Trim()
if ($Version.StartsWith('v') -or $Version.StartsWith('V')) {
    $Version = $Version.Substring(1)
}
if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
    throw "Invalid version '$Version'. Expected something like 0.2.0-alpha."
}

if ($Version -eq $currentVersion) {
    Write-Host "Version is already $Version. Nothing to do." -ForegroundColor Yellow
    exit 0
}

$targets = @(
    @{
        Path    = 'package.json'
        Pattern = '("version"\s*:\s*")[^"]+(")'
        FirstOnly = $true
    },
    @{
        Path    = 'package-lock.json'
        Pattern = '("name"\s*:\s*"geeza",\s*"version"\s*:\s*")[^"]+(")'
        FirstOnly = $false
    },
    @{
        Path    = 'src-tauri/Cargo.toml'
        Pattern = '(\[package\]\s+name\s*=\s*"geeza"\s+version\s*=\s*")[^"]+(")'
        FirstOnly = $true
    },
    @{
        Path    = 'src-tauri/tauri.conf.json'
        Pattern = '("version"\s*:\s*")[^"]+(")'
        FirstOnly = $true
    },
    @{
        Path    = 'src/components/sheets/SettingsView.tsx'
        Pattern = '(GEEZA v)[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?'
        FirstOnly = $false
        NoSuffix  = $true
    },
    @{
        Path    = 'README.md'
        Pattern = '(Текущая версия:\s*`)[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(`)'
        FirstOnly = $true
    }
)

Write-Host "Updating GEEZA version: $currentVersion -> $Version" -ForegroundColor Cyan
if ($DryRun) {
    Write-Host "DRY RUN - files will not be modified." -ForegroundColor Yellow
}

$changed = 0
foreach ($target in $targets) {
    $relativePath = $target.Path
    $source = Read-Source $relativePath
    $content = $source.Text
    $regex = [regex]$target.Pattern
    $found = $regex.Matches($content)

    if ($found.Count -eq 0) {
        throw "Version pattern not found in $relativePath. Update bump_version.ps1."
    }

    $replacement = if ($target.NoSuffix) { '${1}' + $Version } else { '${1}' + $Version + '${2}' }
    $updated = if ($target.FirstOnly) {
        $regex.Replace($content, $replacement, 1)
    } else {
        $regex.Replace($content, $replacement)
    }

    if ($updated -eq $content) {
        Write-Host "  SKIP $relativePath (unchanged)" -ForegroundColor DarkGray
        continue
    }

    if (-not $DryRun) {
        Write-Source $relativePath $source $updated
    }

    $changed++
    Write-Host "  OK   $relativePath" -ForegroundColor Green
}

if ($DryRun) {
    Write-Host "Dry run complete. $changed file(s) would be updated." -ForegroundColor Yellow
    exit 0
}

Write-Host ""
Write-Host "Verifying..." -ForegroundColor Cyan
$failures = 0
foreach ($target in $targets) {
    $content = (Read-Source $target.Path).Text
    if ($content -notmatch [regex]::Escape($Version)) {
        Write-Host "  FAIL $($target.Path)" -ForegroundColor Red
        $failures++
    }
}
if ($failures -gt 0) {
    throw "$failures file(s) do not contain the new version."
}

$skipDirs = @('node_modules', 'dist', 'target', '.git')
$extensions = @('*.rs', '*.toml', '*.ts', '*.tsx', '*.bat', '*.json', '*.ps1', '*.md')
$leftovers = Get-ChildItem -Path $root -Recurse -File -Include $extensions -ErrorAction SilentlyContinue |
    Where-Object { $_.BaseName -ne 'bump_version' } |
    Where-Object { $path = $_.FullName; -not ($skipDirs | Where-Object { $path -match "[\\/]$([regex]::Escape($_))[\\/]" }) } |
    Select-String -SimpleMatch $currentVersion -ErrorAction SilentlyContinue

if ($leftovers) {
    Write-Host "  WARN: old version '$currentVersion' still appears in:" -ForegroundColor Yellow
    foreach ($hit in $leftovers) {
        Write-Host "        $($hit.Path.Replace($root + [System.IO.Path]::DirectorySeparatorChar, '')):$($hit.LineNumber)" -ForegroundColor Yellow
    }
}

Write-Host "Done. $changed file(s) updated to $Version." -ForegroundColor Green
Write-Host "Next: commit, push, and push tag v$Version to trigger GitHub Actions release."
