<p align="center">
  <img src="src-tauri/icons/icon.svg" width="96" alt="">
</p>

<h1 align="center">dota2-guide-sweeper</h1>

<p align="center">
  批量取消 Dota 2 游戏内指南（创意工坊 <code>IntegratedGuide</code>）订阅的 Windows 桌面小工具<br>
  通过本地 Steam 客户端操作 · 不登录网页，不碰密码和 Cookie
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/platform-Windows-lightgrey.svg" alt="Platform: Windows">
</p>

<p align="center"><a href="README.md">English</a> · 简体中文</p>

## 为什么做

Steam 网页上只能一条条取消订阅指南。几个大版本过去，订阅里大部分指南都过时了。
这个工具按版本把它们列出来，一次清掉旧的。

## 状态

| 阶段 | 内容 | 状态 |
|---|---|---|
| M0 | Steamworks 验证（结论见 [docs/steamworks-notes.md](docs/steamworks-notes.md)） | ✅ |
| M1 | Tauri 骨架、Steam 子进程协议、刷新列表、表格展示 | ✅ |
| M2 | 筛选、勾选、解析标题里的版本和位置、作者名 | ✅ |
| M3 | 执行取消（进度、结果报告） | ✅ |
| M4 | 绿色版打包，补充边界情况的处理 | ✅ |
| M5 | 界面支持中文和英文 | ✅ |

## 使用

绿色版，不需要安装：解压 `dota2-guide-sweeper-<版本>-win64.zip`，双击 `dota2-guide-sweeper.exe`。

工具要通过 Steam 客户端读取和取消订阅。每次打开时会先确认 Steam 在运行并且已登录，
没有的话只能选"启动 Steam"或"退出"；Steam 登录好后会自动刷新列表。用到一半 Steam 被关掉，也是同样的处理。

1. 打开后会自动从 Steam 拉取订阅。工具开着时你在别处改了订阅，可以点列表上方搜索框旁边的"刷新"。
2. 表头"版本"旁边的漏斗按版本（从指南标题里识别）选范围，改过默认范围后漏斗变成金色。可以多选，勾上的版本会列出来。
   点大版本右边的小箭头可以展开小版本（比如 7.41a … 7.41f），只勾其中几个；只勾一部分时大版本显示为半选。
   默认除最新版本外都勾上；最新版本刚出（还只到 a，比如 7.42a）时，上一个版本也先保留。
   标题里没有版本号的在最下面的"无版本"，默认不勾。
   Steam 查不到详情的指南（已被删除或封禁）显示为"无法获取详情"，也归在"无版本"里，同样可以取消订阅。
   英雄、位置、语言的表头也有漏斗，可以只看其中几个。它们和搜索一样只影响显示，已经勾选的指南不会因此取消。
3. 勾选要取消订阅的。表头的勾选框可以全选，再去掉想留的；按住 Shift 可以连选。
4. 点"取消订阅"。做完后的结果里可以"撤销"（把刚取消的重新订阅回来）；关掉结果后就不能撤销了。

- 需要 Windows 10/11（自带 WebView2）。只有一个 exe，旁边不需要放别的文件。
- 程序没有付费签名，第一次运行时 Windows 可能提示"已保护你的电脑"，点"更多信息" → "仍要运行"。
- 界面有中文和英文，默认跟随系统语言，右上角可以切换。
- 同一时间只能开一个窗口，再次打开会切回已有的窗口。
- 刷新、取消订阅的那几秒到几分钟里，工具连着 Steam，这时启动不了 Dota 2；做完就不影响了。
- 缓存存在 `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\`。
  不想用了，删掉程序文件夹和这个数据目录即可，不会在系统里留下别的东西。

项目主页：<https://github.com/shizzhang0/dota2-guide-sweeper>

## 工作方式

- 通过本地 Steam 客户端（Steamworks `ISteamUGC`，appid 570）读取和修改订阅，不需要登录网页、不碰密码和 Cookie。
- 界面进程**从不连接 Steam**。只有刷新列表、取消订阅这些操作时，才以 `--steam-worker` 参数启动同一个 exe 作为子进程，
  做完立刻退出。原因：程序连着 Steam 期间，Steam 会认为 Dota 2 在运行，此时启动不了 Dota 2。
- 数据存在 `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\`：
  `cache.json` 是上次拉取的列表，`steam-<哈希>\steam_api64.dll` 是第一次连 Steam 时从 exe 里解压出来的（新版本的工具附带的 dll 不同时，会解压到新文件夹，并删掉旧的）。旧版本留下的 `backups\` 文件夹和 `whitelist.json` 已经不用了，可以删掉。
- 批量取消的流程：逐条取消（失败自动重试 2 次）→ 重新拉列表核对每一条是否真的取消了。
  Steam 中途断开、或连续 3 条失败时会停下，剩下的不动。
- 列表记着所属的 Steam 账号；当前登录的账号对不上时拒绝执行，防止切换账号后误操作。
- 只做清理：订阅新指南请在游戏里操作。重新订阅只用来“撤销”。
- 只列指南：Dota 2 创意工坊里的其他订阅（比如游廊自定义游戏）不会出现，也不会被取消。

## 开发

需要：Rust（MSVC 工具链）、Node.js、WebView2（Win11 自带），运行时需要 Steam 客户端已登录。

```powershell
npm install
npm run tauri dev      # 启动桌面应用
npm run dev            # 只启动前端；在浏览器里打开时自动使用假数据，方便调界面
npm run check          # 前端类型检查
npm test               # 前端单元测试（清理范围、时间格式、英雄名）
cd src-tauri; cargo test   # 后端单元测试（标题解析、提示文字的语言）
npm run package        # 打包绿色版，产物在 release-portable\
```

`steam_api64.dll` 编在 exe 里（`src-tauri/build.rs` 找到它，`src-tauri/src/steam_dll.rs` 负责解压）。
它是延迟加载的，exe 启动时不需要它；Steam 子进程第一次调用 Steam API 前，把它解压到数据目录再加载。界面进程从不加载它。

单独测试 Steam 子进程：

```powershell
'{"op":"list"}' | .\src-tauri\target\debug\dota2-guide-sweeper.exe --steam-worker
```

## 目录

```
src/                前端（Svelte 5 + TypeScript）
  lib/i18n.svelte.ts  界面文字（中文 / 英文）和语言切换
  lib/heroes.ts     英雄英文名 → 官方中文名
  lib/filters.ts    清理范围、默认分界、表头筛选、Shift 连选的纯函数（有单元测试）
  lib/VersionFilter.svelte / ColumnFilter.svelte / GuideTable.svelte / SteamDialog.svelte / Modal.svelte
src-tauri/src/
  main.rs           入口：根据 --steam-worker 决定是界面还是子进程
  worker.rs         Steam 子进程：连接 Steam、执行请求、输出事件
  worker_client.rs  界面进程一侧：启动子进程、读取事件
  protocol.rs       两个进程之间的请求 / 事件定义
  guide.rs          指南数据结构，从标签解析英雄和语言、从标题解析版本和位置
  cache.rs          列表缓存
  steam.rs          查 Steam / Dota 2 进程、从注册表找到并启动 Steam
  steam_dll.rs      编进 exe 的 steam_api64.dll：第一次连 Steam 前解压并加载
  i18n.rs           后端提示文字的语言（tr! 宏），跟着界面切换
docs/               实测记录
scripts/package-portable.ps1   绿色版打包脚本
```

## 许可

[MIT](LICENSE) © Timothy

exe 里附带的 `steam_api64.dll` 是 Valve Steamworks SDK 的运行库，不属于本项目，不适用 MIT 许可。
