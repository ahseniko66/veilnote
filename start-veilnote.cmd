@echo off
setlocal
cd /d "%~dp0backend"
where cargo >nul 2>&1
if errorlevel 1 (
  echo Rust and Cargo are required. Install Rust from https://rustup.rs/ then reopen this file.
  pause
  exit /b 1
)
echo Veilnote - open the local URL printed below after Cargo finishes.
echo Keep this window open. Press Ctrl+C to stop.
cargo run --locked
if errorlevel 1 pause
