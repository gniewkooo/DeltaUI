@echo off
setlocal
cd /d "%~dp0" || exit /b 1
where cargo >nul 2>nul || (
  echo Rust and Cargo are required to rebuild. See README.md.
  exit /b 1
)
if not exist bin mkdir bin
if not exist "bin\nsis-plugins" mkdir "bin\nsis-plugins"
where cl >nul 2>nul || (
  echo Run this script from the x64 Native Tools Command Prompt for Visual Studio.
  exit /b 1
)
where makensis >nul 2>nul || (
  echo Add NSIS 3.11 or newer to PATH.
  exit /b 1
)
if not exist "%VCToolsInstallDir%bin\Hostx64\x86\cl.exe" (
  echo Visual Studio x64-hosted x86 C++ tools are required for the installer plugin.
  exit /b 1
)
if exist "bin\DeltaUI.ico" del /q "bin\DeltaUI.ico"
set "DELTA_INSTALLER_ICON=%CD%\bin\DeltaUI.ico"
cargo build --locked --release || exit /b 1
if not exist "bin\DeltaUI.ico" (
  echo DeltaUI icon was not generated.
  exit /b 1
)
set "DELTA_INSTALLER_ICON="
copy /y "target\release\DeltaUI.exe" "bin\DeltaUI.exe" >nul || exit /b 1
rem The standard Windows NSIS package uses an x86 installer host for x64 apps too.
rem Select both the compiler and libraries explicitly, even in an x64 prompt.
set "LIB=%VCToolsInstallDir%lib\x86;%WindowsSdkDir%Lib\%WindowsSDKVersion%um\x86;%WindowsSdkDir%Lib\%WindowsSDKVersion%ucrt\x86"
"%VCToolsInstallDir%bin\Hostx64\x86\cl.exe" /nologo /O2 /MT /LD /Fo"bin\LicenseScroll.obj" "installer\LicenseScroll.c" /link /MACHINE:X86 /EXPORT:Watch /OUT:"bin\nsis-plugins\LicenseScroll.dll" /IMPLIB:"bin\LicenseScroll.lib" user32.lib || exit /b 1
makensis /WX "installer\DeltaUI-Setup.nsi" || exit /b 1
echo Built bin\DeltaUI-Setup.exe
