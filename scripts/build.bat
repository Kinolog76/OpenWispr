@echo off
REM Build standalone OpenWispr.exe in release mode and copy to dist\OpenWispr\.
cd /d "%~dp0.."

if exist "C:\Program Files\LLVM\bin\libclang.dll" (
    set "LIBCLANG_PATH=C:\Program Files\LLVM\bin"
)
if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe" (
    set "PATH=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;%PATH%"
)

echo Building release binary...
cargo build --release
if errorlevel 1 (
    echo Build failed.
    pause
    exit /b 1
)

if not exist dist\OpenWispr mkdir dist\OpenWispr
copy /Y target\release\OpenWispr.exe dist\OpenWispr\OpenWispr.exe >nul

echo.
echo ============================================================
echo Build done: dist\OpenWispr\OpenWispr.exe
echo Optional installer:
echo   "%%LOCALAPPDATA%%\Programs\Inno Setup 6\ISCC.exe" packaging\installer.iss
echo ============================================================
pause
