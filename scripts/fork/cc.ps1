<#
Fork: start Claude Code in a new, named Windows Terminal tab, so the island can
jump to that exact tab when you click the session.

  cc               -> tab "<project>-1" (next free number)
  cc research      -> tab "<project> - research"
  cc bugs --model opus   (anything after the label goes to claude)

How it works: the tab runs this script with -IslandRun, which sets ISLAND_TAB
and starts claude with a SessionStart hook (-IslandHook). The switches have long
names so claude's short flags (-r, -h, -t...) can't match them. The hook writes
%LOCALAPPDATA%\island-cc\tabs\<session id>.txt = tab title, which the island
reads. /clear and resumed sessions get a new id; the hook covers those too.
#>
param(
    [Parameter(Position = 0)][string]$IslandLabel = "",
    [switch]$IslandRun,
    [switch]$IslandHook,
    [string]$IslandTitle = "",
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Rest = @()
)

$base = Join-Path $env:LOCALAPPDATA "island-cc"
$tabs = Join-Path $base "tabs"

if ($IslandHook) {
    # Hook output would reach Claude's context: stay silent, never fail the session.
    try {
        $tab = $env:ISLAND_TAB
        $payload = [Console]::In.ReadToEnd() | ConvertFrom-Json
        $id = [string]$payload.session_id
        if ($tab -and $id -match '^[0-9a-fA-F-]+$') {
            New-Item -ItemType Directory -Force -Path $tabs | Out-Null
            # .NET writes UTF-8 without a BOM (PowerShell 5's Set-Content adds one).
            [IO.File]::WriteAllText((Join-Path $tabs "$id.txt"), $tab)
        }
    } catch {}
    exit 0
}

if ($IslandRun) {
    $env:ISLAND_TAB = $IslandTitle
    & claude --settings (Join-Path $base "hook-settings.json") @Rest
    exit $LASTEXITCODE
}

if (-not (Get-Command wt.exe -ErrorAction SilentlyContinue)) {
    Write-Error "Windows Terminal (wt.exe) not found."
    exit 1
}

# The SessionStart hook that maps session ids to this tab.
New-Item -ItemType Directory -Force -Path $tabs | Out-Null
$hookCommand = "powershell -NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -IslandHook"
$json = @{ hooks = @{ SessionStart = @(@{ hooks = @(@{ type = "command"; command = $hookCommand }) }) } } |
    ConvertTo-Json -Depth 6
[IO.File]::WriteAllText((Join-Path $base "hook-settings.json"), $json)

# "C:\" would end the quoted argument with \" on Windows PowerShell 5.
$dir = (Get-Location).Path.TrimEnd('\')
$project = Split-Path -Leaf $dir
if ($IslandLabel) {
    $name = "$project - $IslandLabel"
} else {
    # Next number not used by a tab from the last 12 hours.
    $recent = Get-ChildItem -LiteralPath $tabs -Filter *.txt -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -gt (Get-Date).AddHours(-12) } |
        ForEach-Object { (Get-Content -LiteralPath $_.FullName -Raw).Trim() }
    $n = 1
    while ($recent -contains "$project-$n") { $n++ }
    $name = "$project-$n"
}

& wt.exe -w 0 new-tab --title $name --suppressApplicationTitle -d $dir `
    powershell -NoExit -NoProfile -ExecutionPolicy Bypass -File $PSCommandPath -IslandRun -IslandTitle $name @Rest
