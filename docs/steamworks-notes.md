# Steamworks 实测记录

验证阶段（原 `poc/` 命令行程序）和 M1 开发中，在真实账号（约 507 条订阅）上实测得到的结论。
用的是 steamworks-rs 0.13.1，appid 570。

## 获取订阅

- `ISteamUGC::GetSubscribedItems()`（`ugc.subscribed_items(true)`）是本地、实时的订阅 ID 列表，作为权威来源。
- 507 条订阅的类型全部是 `IntegratedGuide`，即 Dota 2 游戏内指南。
- 详情查询每页最多 50 条（`kNumUGCResultsPerPage`），507 条一共 11 页，总耗时 4～5 秒。
- **按 ID 查询（`CreateQueryUGCDetailsRequest` / `query_items`）时，`time_added_to_user_list` 永远是 0。**
  要拿到订阅时间，必须走按用户列表的查询：`query_user(account, UserList::Subscribed, UGCType::All,
  UserListOrder::SubscriptionDateDesc, AppIDs::Both{570, 570}, page)`。
  这个查询走服务器，可能有缓存，所以要以本地 `subscribed_items()` 为准做核对：服务器多返回的丢掉，缺的再按 ID 补查。

## 指南的元数据

- 标签固定是三个：`hero build` + 英雄英文名（如 `Lion`、`Ogre Magi`）+ Steam 语言代码（`english`、`russian`、`schinese`……）。
  507 条全部能解析出英雄和语言。
- 语言分布：english 271、russian 182、schinese 43、ukrainian 6、spanish 4、turkish 1。
- 标题前缀带版本号和位置：`7.42a (Offlane) ...`、`7.32c (Поддержка) ...`，是游戏自动加的。
  507 条里 465 条有完整前缀；另有 20 条只在标题里写了版本号（`7.37e ...`、`[7.05+]`、`... 7.00(full support)`），
  22 条完全没有版本号。有几条标题开头是 `215.192 (...)` 这种，不是版本号，所以只认 `6.xx` / `7.xx`。
- 位置的文字随指南语言变化，实测见到的写法（解析规则在 `src-tauri/src/guide.rs`）：

  | 位置 | 写法 |
  |---|---|
  | core 核心 | Core、Основа、核心 |
  | support 辅助 | Support、Поддержка、Підтримка、辅助、Apoyo |
  | offlane 劣单 | Offlane、Оффлэйн、劣单、Складна лінія、Solo lateral |
  | roamer 游走 | Roamer、Роумер、游走 |
  | jungle 打野 | Лесник、打野 |
  | 未识别，保留原文 | Лідер（乌克兰语，对应哪个位置不确定） |

## 作者昵称

- 作者只给 SteamID。昵称要先调 `ISteamFriends::RequestUserInformation(id, true)`（只要名字），
  返回 `true` 表示需要异步获取，之后泵回调，直到 `GetFriendPersonaName` 不再返回 `"[unknown]"`。
- 实测 197 个作者在 2 秒内全部拿到，整个刷新（详情加昵称）约 2.7 秒。超时设为 10 秒，拿不到的留空。

## 取消订阅 / 重新订阅

- `UnsubscribeItem` / `SubscribeItem` 都能用，回调返回 `Ok`。
- **回调成功时，本地列表还没刷新**：要继续泵回调，约 1 秒后 `subscribed_items()` 才会更新。
  所以判断成败以回调结果为准，全部做完后再统一拉一次列表核对。
- 取消订阅后，`item_state` 仍保留 `INSTALLED`：本地文件不会马上删除，由 Steam/Dota 自己清理。
- 重新订阅后，Steam 会重新下载这条指南（`NEEDS_UPDATE | DOWNLOADING`），约 3 秒后变成 `INSTALLED`。
- 重新订阅后，订阅时间（`time_added_to_user_list`）会变成重新订阅的时间，原来的订阅时间找不回来。
- M3 实测：取消 2 条，每条间隔 200 毫秒、全部做完后重新拉列表核对，总共 7 秒；撤销（重新订阅 2 条）约 6 秒。
  新开的子进程拉列表时，订阅数已经是取消后的数量，所以"做完再统一核对"是可靠的。
- 后来改为：在同一个子进程里做完后，边泵回调边重读 `subscribed_items()`，等报成功的条目都体现出来（最多 5 秒）再核对，
  列表在旧列表上增删，不再开第二个子进程重新拉整个列表。订阅多的时候，重新拉列表要查几页详情和作者名，要多花好几秒。

## 和 Dota 2 并行

| 场景 | 结果 |
|---|---|
| Dota 2 已经开着，再连接 Steam API | 正常，Dota 2 不受影响 |
| 程序连着 Steam API（appid 570）时，从 Steam 启动 Dota 2 | **失败，Steam 报错** |

因此界面进程从不连接 Steam；只在刷新或执行操作时启动 `--steam-worker` 子进程，做完立刻退出。

## 打包（M4）

- release 版 exe 是 Windows 窗口程序（`windows_subsystem = "windows"`），没有控制台。
  界面进程用 `Stdio::piped()` 启动它的 `--steam-worker` 子进程，stdin/stdout 照样能通信（已实测）。
  但在 PowerShell 里直接 `'...' | .\x.exe --steam-worker` 拿不到输出：PowerShell 不会等窗口程序结束，
  也不接管它的输出。命令行测试 release 版要用 `ProcessStartInfo` 显式重定向。
- `ISteamUser::BLoggedOn()`（`user().logged_on()`）可以判断 Steam 是否还在线：启动时检查一次，
  批量操作的每一条之前也检查一次，Steam 中途退出时能马上停下，不用一条条等超时。
- release 配置加 `strip`、`lto`、`opt-level = "s"` 后，exe 从 11.8 MB 降到 7.9 MB，zip 约 2.8 MB。

## 启动 Steam

- Steam 的位置在注册表 `HKCU\Software\Valve\Steam` 的 `SteamExe`（如 `c:/program files (x86)/steam/steam.exe`），
  兜底再看 `SteamPath` 和默认安装目录。
- 用 `steam.exe -silent` 启动：直接进托盘、不弹主窗口；有保存的登录时会自动登录。
- 实测（已保存登录）：启动后约 0.5 秒能看到 `steam.exe` 进程，约 10 秒后 `SteamAPI_Init` + `BLoggedOn()` 成功。
  界面每 2 秒轮询一次（先查进程，进程在了再用 `ping` 请求试连 Steam API）。
- Steam 刚启动过、查询有缓存时，拉 507 条订阅加作者名只要约 0.3 秒；冷启动时是 3～5 秒。

## 其他

- `Client::init_app(570)` 会设置 `SteamAppId` 环境变量，不需要 `steam_appid.txt`。
- Steam 没开时，初始化报 `NoSteamClient("Cannot create IPC pipe to Steam client process...")`。
- steam_api 会往 stdout 打印 `Setting breakpad minidump AppID = 570` 之类的日志，子进程协议要能跳过这些行
  （我们用 `@@sweeper ` 前缀区分）。
- `steam_api64.dll` 默认是隐式链接，exe 启动时就要能找到它，即使界面进程不连 Steam 也一样。
  现在改成了延迟加载（/DELAYLOAD）+ 把 dll 编进 exe，Steam 子进程用到前才解压、加载，见 `src-tauri/src/steam_dll.rs`。
