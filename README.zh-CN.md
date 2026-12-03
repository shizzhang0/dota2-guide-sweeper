<div align="center">

<img src="src-tauri/icons/icon.svg" width="112" height="112" alt="">

# dota2-guide-sweeper

按版本批量取消过时的 Dota 2 指南订阅

[![CI](https://github.com/shizzhang0/dota2-guide-sweeper/actions/workflows/ci.yml/badge.svg)](https://github.com/shizzhang0/dota2-guide-sweeper/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) ![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey.svg)

[English](README.md) · **简体中文**

</div>

订阅的指南会一直留在 Dota 2 游戏内的指南列表里，几个版本过去，大部分都已过时。Steam 网页上只能逐条取消订阅。

本工具按标题中的版本号列出已订阅的指南，一次取消旧版本的订阅。所有操作都通过本机的 Steam 客户端完成：不登录网页，不读取密码和 Cookie，不修改游戏文件。

![展开版本筛选的指南列表](docs/images/main-zh.png)

## 下载和运行

需要 Windows 10 / 11（64 位），并已安装 Steam 客户端。

1. 从 <https://github.com/shizzhang0/dota2-guide-sweeper/releases> 下载 `dota2-guide-sweeper-<版本>-win64.zip`
2. 解压到任意位置，运行 `dota2-guide-sweeper.exe`，无需安装
3. 如果 Steam 未运行或未登录，工具会提示启动 Steam，登录后自动读取订阅列表

> [!NOTE]
> **弹出“Windows 已保护你的电脑”？** 程序没有代码签名，第一次运行时 SmartScreen 可能拦截。点击 **更多信息 → 仍要运行** 即可。

卸载时，删除程序所在的文件夹和 `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\` 即可。

## 已知限制

- **工作期间无法启动 Dota 2**（几秒到几分钟）：完成之前，Steam 会把本工具视为 Dota 2
- Dota 2 已在运行时，游戏内的指南列表可能需要重启游戏后才会更新
- 版本只从标题识别：标题写着旧版本的指南，即使作者后来更新过，也按旧版本处理
- Steam 当前登录的账号与列表所属账号不一致时，工具会拒绝执行，需要先刷新

## 开发

[Tauri 2](https://tauri.app/)（Rust）+ Svelte 5 + TypeScript。需要 Rust（MSVC 工具链）和 Node.js，运行时需要已登录的 Steam 客户端。

```powershell
npm install
npm run tauri dev          # 启动桌面应用
npm run dev                # 只启动前端，在浏览器中使用假数据
npm run check; npm test    # 前端类型检查和单元测试
cd src-tauri; cargo test   # 后端单元测试
npm run package            # 打包绿色版，产物在 release-portable\
```

界面进程从不连接 Steam。刷新、取消订阅和撤销时，它以 `--steam-worker` 参数启动同一个 exe 作为子进程，完成后立即退出；这是因为程序以 Dota 2 的 appid（570）连着 Steam 时，Steam 不会启动游戏。`steam_api64.dll` 编在 exe 里，第一次调用 Steam 前解压到数据目录。Steamworks 验证记录见 [docs/steamworks-notes.md](docs/steamworks-notes.md)。

## 许可

[MIT](LICENSE)。exe 中附带的 `steam_api64.dll` 是 Valve Steamworks SDK 的运行库，不适用 MIT 许可。本项目与 Valve 无关，Dota 2 和 Steam 是 Valve Corporation 的商标。
