@echo off
setlocal

rem Ejecuta este script desde cualquier carpeta.
cd /d "%~dp0"

echo Compilando la version release de agenda...
cargo build --release
if errorlevel 1 (
    echo.
    echo ERROR: la compilacion release fallo.
    exit /b 1
)

echo.
echo Compilacion completada correctamente.
echo Ejecutable: "%CD%\target\release\agenda.exe"
exit /b 0
