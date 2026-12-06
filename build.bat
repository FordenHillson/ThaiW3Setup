@echo off
setlocal enabledelayedexpansion

echo === Building ThaiW3Setup UI ===
call npm.cmd --prefix ui ci --no-audit --no-fund
if errorlevel 1 exit /b 1
call npm.cmd --prefix ui run build
if errorlevel 1 exit /b 1

echo === Building Rust release binaries ===
cargo build --release -p thaiw3-setup --features custom-protocol
if errorlevel 1 exit /b 1

for /f "usebackq delims=" %%v in (`powershell -NoProfile -Command "(Select-String -Path 'Cargo.toml' -Pattern 'version\s*=\s*\"([^\"]+)\"' | Select-Object -First 1).Matches.Groups[1].Value"`) do set "VERSION=%%v"
if "%VERSION%"=="" set "VERSION=1.0.0-alpha.1"

echo === Staging portable build v%VERSION% ===
if exist dist\ThaiW3Setup rmdir /s /q dist\ThaiW3Setup
mkdir dist\ThaiW3Setup
copy /y target\release\ThaiW3Setup.exe dist\ThaiW3Setup\ThaiW3Setup.exe >nul
xcopy /e /i /y assets dist\ThaiW3Setup\assets >nul
if exist README.md copy /y README.md dist\ThaiW3Setup\README.md >nul
if exist LICENSE copy /y LICENSE dist\ThaiW3Setup\LICENSE.txt >nul
if exist NOTICE copy /y NOTICE dist\ThaiW3Setup\NOTICE.txt >nul
if exist LICENSES xcopy /e /i /y LICENSES dist\ThaiW3Setup\LICENSES >nul

powershell -NoProfile -Command ^
  "$zip = 'dist/ThaiW3Setup-%VERSION%.zip'; if (Test-Path $zip) { Remove-Item $zip }; Compress-Archive -Path 'dist/ThaiW3Setup/*' -DestinationPath $zip; $h = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower(); \"$h  ThaiW3Setup-%VERSION%.zip\" | Out-File -Encoding ascii \"$zip.sha256\""
if errorlevel 1 exit /b 1

if /i "%~1"=="nsis" set "BUILD_NSIS=1"
if "%BUILD_NSIS%"=="1" (
  echo === Building NSIS installer ===
  call npx.cmd --yes @tauri-apps/cli@2 build --bundles nsis
  if errorlevel 1 exit /b 1
)

echo === Done: dist\ThaiW3Setup-%VERSION%.zip ===
