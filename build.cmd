@echo off
setlocal
cd /d "%~dp0" || exit /b 1
where cargo >nul 2>nul || (
  echo Rust and Cargo are required to rebuild. See README.md.
  exit /b 1
)
cargo test --locked %* || exit /b 1
cargo build --locked --release %* || exit /b 1
if not exist bin mkdir bin
copy /y "target\release\DeltaUI.exe" "bin\DeltaUI.exe" >nul || exit /b 1
echo Built bin\DeltaUI.exe
