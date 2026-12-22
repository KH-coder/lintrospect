$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$Repo = if ($env:LINTROSPECT_REPO) { $env:LINTROSPECT_REPO } else { "KH-coder/lintrospect" }
$Version = if ($env:LINTROSPECT_VERSION) { $env:LINTROSPECT_VERSION } else { "latest" }
$DefaultInstallDir = if ($env:LOCALAPPDATA) {
    Join-Path $env:LOCALAPPDATA "lintrospect\bin"
} else {
    Join-Path $HOME "AppData\Local\lintrospect\bin"
}
$InstallDir = if ($env:LINTROSPECT_INSTALL_DIR) { $env:LINTROSPECT_INSTALL_DIR } else { $DefaultInstallDir }

if ($env:LINTROSPECT_DOWNLOAD_BASE_URL) {
    $BaseUrl = $env:LINTROSPECT_DOWNLOAD_BASE_URL.TrimEnd("/")
} elseif ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
} else {
    $BaseUrl = "https://github.com/$Repo/releases/download/$Version"
}

$Asset = "lintrospect-windows-x86_64.zip"
$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("lintrospect-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    $ZipPath = Join-Path $TempDir $Asset
    $ChecksumsPath = Join-Path $TempDir "SHA256SUMS.txt"
    Invoke-WebRequest -Uri "$BaseUrl/$Asset" -OutFile $ZipPath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $ChecksumsPath -UseBasicParsing

    $Expected = $null
    foreach ($Line in Get-Content $ChecksumsPath) {
        if ($Line -match "^([0-9a-fA-F]{64})\s+\*?(.+)$") {
            if ($Matches[2].Trim() -eq $Asset) {
                $Expected = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $Expected) {
        throw "checksum for $Asset not found in SHA256SUMS.txt"
    }

    $Actual = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected) {
        throw "checksum mismatch for $Asset"
    }

    $ExtractDir = Join-Path $TempDir "extract"
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force
    $Binary = Join-Path $ExtractDir "lintrospect.exe"
    if (-not (Test-Path $Binary)) {
        throw "archive did not contain lintrospect.exe"
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    $Destination = Join-Path $InstallDir "lintrospect.exe"
    Copy-Item -Path $Binary -Destination $Destination -Force

    if ($env:LINTROSPECT_NO_MODIFY_PATH -ne "1") {
        $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
        $Entries = @($UserPath -split ";" | Where-Object { $_ })
        if ($Entries -notcontains $InstallDir) {
            [Environment]::SetEnvironmentVariable("Path", (($Entries + $InstallDir) -join ";"), "User")
            Write-Host "Added $InstallDir to the user PATH."
        }
    }
    if (($env:Path -split ";") -notcontains $InstallDir) {
        $env:Path = "$InstallDir;$env:Path"
    }

    Write-Host "Installed lintrospect to $Destination"
    & $Destination --version
} finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
