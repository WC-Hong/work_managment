@echo off
REM 用 debug 模式啟動 Tauri app（前端 Vite dev server + Rust debug build，有熱重載）。
REM 用法：在檔案總管雙擊，或在 cmd 執行 debug.bat
chcp 65001 >nul
setlocal
cd /d "%~dp0"

where yarn >nul 2>nul
if errorlevel 1 (
  echo 找不到 yarn，請先安裝：npm install -g yarn
  goto :fail
)

where cargo >nul 2>nul
if errorlevel 1 (
  echo 找不到 cargo，請先安裝 Rust：https://rustup.rs
  goto :fail
)

REM 第一次執行時安裝前端套件。
if not exist node_modules (
  echo ==^> 安裝前端套件
  call yarn install
  if errorlevel 1 goto :fail
)

REM Rust panic 時印出完整的 backtrace。
set RUST_BACKTRACE=1

echo ==^> 啟動 tauri dev
call yarn tauri dev
if errorlevel 1 goto :fail
exit /b 0

:fail
echo.
echo 啟動失敗，按任意鍵關閉視窗。
pause >nul
exit /b 1
