# Work Managment

## Develop Envirement

### Tools

| 工具 | 版本 | 用途 |
| --- | --- | --- |
| [Node.js](https://nodejs.org/) | 22 LTS 以上 | 前端建置（Vite + React + TypeScript） |
| [Yarn](https://classic.yarnpkg.com/) | 1.x | 前端套件管理（專案使用 `yarn.lock`） |
| [Rust](https://rustup.rs/)（rustup / cargo） | 1.85 以上（crate 使用 edition 2024） | Tauri 後端 |
| [Tauri CLI](https://tauri.app/) | 2.x | 已列在 devDependencies，`yarn install` 後即可用 `yarn tauri` |

平台需求（Windows）：

- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)：勾選「使用 C++ 的桌面開發」，Rust 編譯需要 MSVC linker
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)：Windows 10/11 通常已內建

## Development Quick Start

## Debug

