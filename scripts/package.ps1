#requires -Version 5.1
<#
.SYNOPSIS
    Упаковка готовых артефактов RGHub в dist/.

.DESCRIPTION
    Ничего не компилирует: берёт уже собранные release-бинарники приложения
    (target/release) и установщика (installer/target/release), а также
    vendor/WebView2Loader.dll, LICENSE и README.md.

    Результат в dist/:
      rghub-setup.exe
      rghub-portable-windows-x64.zip  (папка RGHub/ с portable-набором)
      SHA256SUMS.txt

.PARAMETER Root
    Корень репозитория. По умолчанию — родительская папка scripts/.
#>
[CmdletBinding()]
param(
    [string]$Root
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($Root)) {
    $scriptDir = $PSScriptRoot
    if ([string]::IsNullOrWhiteSpace($scriptDir)) {
        $scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    }
    $Root = Split-Path -Parent $scriptDir
}
$rootPath = [System.IO.Path]::GetFullPath($Root)

function Get-CargoPackageVersion {
    param(
        [Parameter(Mandatory = $true)][string]$ManifestPath
    )
    if (-not (Test-Path -LiteralPath $ManifestPath -PathType Leaf)) {
        throw "Не найден $ManifestPath"
    }
    $match = Select-String -LiteralPath $ManifestPath -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $match) {
        throw "Не удалось определить version в $ManifestPath"
    }
    return $match.Matches[0].Groups[1].Value
}

$dist = Join-Path $rootPath 'dist'

$rootVersion = Get-CargoPackageVersion (Join-Path $rootPath 'Cargo.toml')
$installerVersion = Get-CargoPackageVersion (Join-Path $rootPath 'installer\Cargo.toml')
if ($rootVersion -ne $installerVersion) {
    throw "Версии не совпадают: Cargo.toml = $rootVersion, installer/Cargo.toml = $installerVersion"
}

$setupSource = Join-Path $rootPath 'installer\target\release\rghub-setup.exe'
$portableFiles = [ordered]@{
    'rghub-ui.exe'       = Join-Path $rootPath 'target\release\rghub-ui.exe'
    'rghub.exe'          = Join-Path $rootPath 'target\release\rghub.exe'
    'WebView2Loader.dll' = Join-Path $rootPath 'vendor\WebView2Loader.dll'
    'LICENSE'            = Join-Path $rootPath 'LICENSE'
    'README.md'          = Join-Path $rootPath 'README.md'
}

$required = @($setupSource) + @($portableFiles.Values)
foreach ($file in $required) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
        throw "Не найден обязательный файл: $file. Сначала соберите приложение и установщик в release."
    }
    if ((Get-Item -LiteralPath $file).Length -le 0) {
        throw "Пустой обязательный файл: $file"
    }
}

if (Test-Path -LiteralPath $dist) {
    Remove-Item -LiteralPath $dist -Recurse -Force
}
New-Item -ItemType Directory -Path $dist | Out-Null

Copy-Item -LiteralPath $setupSource -Destination (Join-Path $dist 'rghub-setup.exe')

$stage = Join-Path $env:TEMP ('rghub-package-' + [Guid]::NewGuid().ToString('N'))
$zipPath = Join-Path $dist 'rghub-portable-windows-x64.zip'
try {
    $appStage = Join-Path $stage 'RGHub'
    New-Item -ItemType Directory -Path $appStage -Force | Out-Null
    foreach ($name in $portableFiles.Keys) {
        Copy-Item -LiteralPath $portableFiles[$name] -Destination (Join-Path $appStage $name)
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $stage,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )
}
finally {
    if (Test-Path -LiteralPath $stage) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}

$artifacts = @('rghub-setup.exe', 'rghub-portable-windows-x64.zip')
$sumLines = foreach ($name in $artifacts) {
    $hash = (Get-FileHash -LiteralPath (Join-Path $dist $name) -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $name"
}
$sumsPath = Join-Path $dist 'SHA256SUMS.txt'
[System.IO.File]::WriteAllLines($sumsPath, [string[]]$sumLines, [System.Text.UTF8Encoding]::new($false))

Write-Host "RGHub $rootVersion упакован в $dist"
Get-ChildItem -LiteralPath $dist -File |
    Sort-Object Name |
    ForEach-Object { '  {0,-38} {1,10:N0} байт' -f $_.Name, $_.Length }
