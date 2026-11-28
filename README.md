# dota2-guide-sweeper

批量取消 Dota 2 游戏内指南（创意工坊 `IntegratedGuide`）订阅的 Windows 桌面小工具。

## 状态

验证阶段。`poc/` 是一个 Rust 命令行验证程序，已确认：

- 通过本地 Steam 客户端（Steamworks `ISteamUGC`，appid 570）能拿到全部订阅及详情，标签里带英雄名和语言
- 取消订阅 / 重新订阅接口可用
- Dota 2 运行时可以正常调用；但工具连着 Steam 期间无法启动 Dota 2，所以 Steam 操作要放在短时子进程里

## 计划

- Tauri 2 + [steamworks-rs](https://github.com/Noxime/steamworks-rs)
- 列表、筛选（英雄 / 语言 / 作者 / 版本号 / 更新时间）、多选、白名单
- 取消前导出备份，支持一键重新订阅

## 运行验证程序

需要 Steam 客户端已登录并在运行。

```powershell
cd poc
cargo build
# steam_api64.dll 需放在 exe 旁边
Copy-Item (Get-ChildItem target\debug\build -Recurse -Filter steam_api64.dll | Select-Object -First 1).FullName target\debug\
.\target\debug\guide-poc.exe list
```

其他命令：`state <id>`、`unsub <id>`、`sub <id>`、`toggle <id>`、`hold <秒>`。

## 许可

[MIT](LICENSE) © Timothy
