# 下載 FFmpeg / FFprobe 至 src-tauri/resources/ffmpeg（規格 §17.1／§17.3）
# 預設來源：BtbN/FFmpeg-Builds (GitHub CDN，gpl 全功能 build，含 ffmpeg/ffprobe)
[CmdletBinding()]
param(
    [string]$Url = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"   # 關閉 IWR 進度列以避免極端拖慢
$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root "src-tauri\resources\ffmpeg"
New-Item -ItemType Directory -Force -Path $target | Out-Null

$ffmpegExe = Join-Path $target "ffmpeg.exe"
$ffprobeExe = Join-Path $target "ffprobe.exe"

if ((Test-Path $ffmpegExe) -and (Test-Path $ffprobeExe)) {
    Write-Host "FFmpeg 已存在，略過下載。" -ForegroundColor Green
    & $ffmpegExe -version | Select-Object -First 1
    return
}

Write-Host "下載 FFmpeg build: $Url" -ForegroundColor Cyan
$zip = Join-Path $env:TEMP "ffmpeg-build.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue
# curl 支援斷點續傳且速度較快
curl.exe -L -C - -o $zip --retry 3 --retry-delay 2 $Url
if (-not (Test-Path $zip)) { throw "下載失敗" }

Write-Host "解壓縮 (tar.exe) ..." -ForegroundColor Cyan
$extract = Join-Path $env:TEMP "ffmpeg-extract"
if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
New-Item -ItemType Directory -Force -Path $extract | Out-Null
tar -xf $zip -C $extract
if ($LASTEXITCODE -ne 0) {
    Write-Host "tar 解壓失敗，改用 .NET ZipFile ..." -ForegroundColor Yellow
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::ExtractToDirectory($zip, $extract)
}

$bin = Get-ChildItem -Path $extract -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
if (-not $bin) { throw "找不到 ffmpeg.exe" }
$binDir = $bin.DirectoryName

Copy-Item (Join-Path $binDir "ffmpeg.exe") $ffmpegExe -Force
Copy-Item (Join-Path $binDir "ffprobe.exe") $ffprobeExe -Force

# 授權文件（規格 §17.3）
$lic = Get-ChildItem -Path $extract -Recurse -Filter "gpl.txt" | Select-Object -First 1
if ($lic) { Copy-Item $lic.FullName (Join-Path $target "LICENSE.txt") -Force }

Write-Host "完成。版本:" -ForegroundColor Green
& $ffmpegExe -version | Select-Object -First 1
& $ffprobeExe -version | Select-Object -First 1
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Remove-Item $extract -Recurse -Force -ErrorAction SilentlyContinue