@echo off
setlocal
cd /d "%~dp0"
where git >nul 2>nul || (echo Installa Git da https://git-scm.com/download/win & pause & exit /b 1)
if not exist .git (
  git init -b main || goto errore
  git remote add origin https://github.com/bozzooozzo/QuacherRust.git
  git fetch origin || goto errore
  git reset origin/HEAD >nul 2>nul || git reset origin/main >nul 2>nul || git reset origin/master || goto errore
)
set /p VER=Numero della nuova versione (es. 1.0.0): 
if "%VER%"=="" exit /b 1
git add -A || goto errore
git diff --cached --quiet || git commit -m "Versione %VER%" || goto errore
git tag v%VER% || goto errore
git push origin HEAD v%VER% || goto errore
echo.
echo Fatto. Tra qualche minuto la release sara' su GitHub.
echo https://github.com/bozzooozzo/QuacherRust/actions
pause
exit /b 0
:errore
echo Qualcosa non ha funzionato: leggi il messaggio qui sopra.
pause
exit /b 1
