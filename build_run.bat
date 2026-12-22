@echo off
setlocal

rem Ejecuta este script desde cualquier carpeta.
cd /d "%~dp0"

echo [1/2] Compilando la aplicacion...
cargo build
if errorlevel 1 (
    echo.
    echo ERROR: la compilacion fallo.
    exit /b 1
)

echo.
echo [2/2] Iniciando agenda...
cargo run
set "EXIT_CODE=%errorlevel%"

if not "%EXIT_CODE%"=="0" (
    echo.
    echo ERROR: la aplicacion termino con codigo %EXIT_CODE%.
)

exit /b %EXIT_CODE%
