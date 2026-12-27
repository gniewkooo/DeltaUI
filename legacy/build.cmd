@echo off
setlocal
cd /d "%~dp0" || exit /b 1
if not exist bin mkdir bin
"%WINDIR%\Microsoft.NET\Framework\v4.0.30319\csc.exe" /nologo /target:winexe /optimize+ /out:bin\DeltaStudioRGB.exe *.cs
exit /b %errorlevel%
