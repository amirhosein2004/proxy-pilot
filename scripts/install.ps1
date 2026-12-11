$ErrorActionPreference = "Stop"

$Repo = "amirhosein2004/proxy-pilot"
$Version = if ($env:PROXY_PILOT_VERSION) { $env:PROXY_PILOT_VERSION } else { "latest" }
$AssetName = "proxy-pilot-windows-amd64.exe"
$BinDir = Join-Path $env:LOCALAPPDATA "proxy-pilot\bin"
$BinPath = Join-Path $BinDir "proxy-pilot.exe"
$ConfigDir = Join-Path $env:APPDATA "proxy-pilot"
$ConfigPath = Join-Path $ConfigDir "config.yaml"

$BaseUrl = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("proxy-pilot-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir -Force | Out-Null

try {
    $BinTmp = Join-Path $TmpDir $AssetName
    $ShaTmp = Join-Path $TmpDir "$AssetName.sha256"

    Write-Host "==> Downloading $AssetName ($Version)..."
    Invoke-WebRequest -Uri "$BaseUrl/$AssetName" -OutFile $BinTmp
    Invoke-WebRequest -Uri "$BaseUrl/$AssetName.sha256" -OutFile $ShaTmp

    Write-Host "==> Verifying SHA-256 checksum..."
    $ExpectedHash = (Get-Content $ShaTmp -Raw).Trim().Split()[0].ToLower()
    $ActualHash = (Get-FileHash $BinTmp -Algorithm SHA256).Hash.ToLower()
    if ($ActualHash -ne $ExpectedHash) {
        throw "SHA-256 mismatch! Expected $ExpectedHash, got $ActualHash"
    }

    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    Copy-Item $BinTmp $BinPath -Force

    $XrayCmd = Get-Command xray -ErrorAction SilentlyContinue
    $XrayBin = if ($XrayCmd) { $XrayCmd.Source } else { Join-Path $BinDir "xray.exe" }
    if (-not (Test-Path $XrayBin)) {
        Write-Host "==> Xray not found; downloading official Xray-core for Windows..."
        $XrayZip = Join-Path $TmpDir "Xray-windows-64.zip"
        $XrayExtract = Join-Path $TmpDir "xray"
        Invoke-WebRequest -Uri "https://github.com/XTLS/Xray-core/releases/latest/download/Xray-windows-64.zip" -OutFile $XrayZip
        Expand-Archive -Path $XrayZip -DestinationPath $XrayExtract -Force
        Copy-Item (Join-Path $XrayExtract "xray.exe") $XrayBin -Force
        foreach ($dat in @("geoip.dat", "geosite.dat")) {
            $datPath = Join-Path $XrayExtract $dat
            if (Test-Path $datPath) { Copy-Item $datPath (Join-Path $BinDir $dat) -Force }
        }
    } else {
        Write-Host "==> Xray already installed at $XrayBin (skipping)."
    }

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($UserPath -notlike "*$BinDir*") {
        $NewPath = if ($UserPath) { "$UserPath;$BinDir" } else { $BinDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$env:Path;$BinDir"
        Write-Host "==> Added $BinDir to user PATH."
    }

    New-Item -ItemType Directory -Path $ConfigDir -Force | Out-Null
    $XrayConfig = Join-Path $ConfigDir "xray-config.json"
    if (-not (Test-Path $XrayConfig) -or ((Get-Item $XrayConfig).Length -eq 0)) {
        Write-Host "==> Initializing minimal Xray config at $XrayConfig..."
        @'
{
  "inbounds": [
    {
      "port": 10808,
      "listen": "127.0.0.1",
      "protocol": "socks",
      "settings": { "udp": true }
    }
  ],
  "outbounds": [
    { "tag": "direct", "protocol": "freedom" }
  ]
}
'@ | Set-Content -Path $XrayConfig -Encoding UTF8
    }

    if (-not (Test-Path $ConfigPath)) {
        Write-Host "==> Creating default config at $ConfigPath..."
        Invoke-WebRequest -Uri "https://raw.githubusercontent.com/$Repo/main/config.example.yaml" -OutFile $ConfigPath
        $YamlXrayBin = $XrayBin -replace '\\', '/'
        $YamlXrayConfig = $XrayConfig -replace '\\', '/'
        $Content = Get-Content -Path $ConfigPath -Raw
        $Content = $Content -replace 'binary_path:.*', "binary_path: `"$YamlXrayBin`""
        $Content = $Content -replace 'config_path:.*', "config_path: `"$YamlXrayConfig`""
        Set-Content -Path $ConfigPath -Value $Content -Encoding UTF8
    } else {
        Write-Host "==> Existing $ConfigPath preserved."
    }

    Write-Host ""
    $InstalledVersion = & $BinPath --version
    Write-Host "proxy-pilot installed successfully ($InstalledVersion) at $BinPath!"
    Write-Host "Next steps:"
    Write-Host "  1. Import your vless:// links:  proxy-pilot import --config `"$ConfigPath`""
    Write-Host "  2. Run the daemon:              proxy-pilot run --config `"$ConfigPath`""
} finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
