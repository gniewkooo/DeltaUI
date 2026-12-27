@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "portable=%TEMP%\delta-rust-1.100.1"
where cargo >nul 2>nul && goto build
if not exist "%portable%\bin\cargo.exe" (
  echo Rust and Cargo are required to rebuild. See README.md.
  exit /b 1
)
set "CARGO_HOME=%portable%\cargo-home"
set "PATH=%portable%\bin;%portable%\lib\rustlib\x86_64-pc-windows-gnu\bin;C:\msys64\ucrt64\bin;%PATH%"
:build
cargo test --locked --offline || exit /b 1
cargo build --locked --offline --release || exit /b 1
if not exist bin mkdir bin
copy /y "target\release\dark-project-delta.exe" "bin\DarkProjectDelta.exe" >nul || exit /b 1
echo Built bin\DarkProjectDelta.exe
