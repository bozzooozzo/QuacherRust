@echo off
setlocal
cd /d "%~dp0"
echo === Build Quacher per Windows x64 ===
where cargo >nul 2>nul || (
  echo ERRORE: installa Rust da https://rustup.rs e riapri il terminale.
  pause
  exit /b 1
)
cargo build --release --bins
if errorlevel 1 goto error
where ISCC.exe >nul 2>nul
if errorlevel 1 (
  echo ERRORE: installa Inno Setup 6 da https://jrsoftware.org/isinfo.php
  pause
  exit /b 1
)
for /f "tokens=3 delims= " %%V in ('findstr /b "version =" Cargo.toml') do set VERSION=%%~V
set VERSION=%VERSION:"=%
echo v%VERSION%>version.txt
if not exist installer\output mkdir installer\output
ISCC.exe /DAppVersion=%VERSION% installer\quacher.iss
if errorlevel 1 goto error
echo.
echo Installer creato in: installer\output\Quacher-Setup-%VERSION%-x64.exe
pause
exit /b 0
:error
echo.
echo Build non riuscita. Controlla gli errori qui sopra.
pause
exit /b 1
