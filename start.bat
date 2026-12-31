@echo off
setlocal
cd /d "%~dp0"
if exist "target\release\fiel.exe" (start "" "target\release\fiel.exe" %* & goto :eof)
where cargo >nul 2>nul || (
  echo Rust is not installed. Get it from https://rustup.rs
  pause & goto :eof
)
echo First run: building Fiel in release mode. This takes a few minutes...
cargo build --release || (pause & goto :eof)
start "" "target\release\fiel.exe" %*
