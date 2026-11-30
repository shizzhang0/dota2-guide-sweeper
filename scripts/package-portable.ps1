# 打包绿色版：编译 release → 收集 exe、steam_api64.dll、LICENSE、使用说明 → 压成 zip
# 用法（在项目根目录）：npm run package
# 产物：release-portable\dota2-guide-sweeper-<版本>-win64.zip

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Get-Content src-tauri\tauri.conf.json -Raw | ConvertFrom-Json).version
$name = "dota2-guide-sweeper-$version-win64"
$out = Join-Path $root 'release-portable'
$stage = Join-Path $out $name
$zip = Join-Path $out "$name.zip"

Write-Host "== 编译 release 版（v$version）"
# tauri.conf.json 里 bundle.active = false：只编 exe，不生成安装包
npm run tauri build
if ($LASTEXITCODE -ne 0) { throw "tauri build 失败（退出码 $LASTEXITCODE）" }

$release = Join-Path $root 'src-tauri\target\release'
$exe = Join-Path $release 'dota2-guide-sweeper.exe'
$dll = Join-Path $release 'steam_api64.dll'
foreach ($f in $exe, $dll) {
    if (-not (Test-Path $f)) { throw "找不到 $f" }
}

Write-Host "== 收集文件到 $stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $exe, $dll, (Join-Path $root 'LICENSE') $stage

# 使用说明：带 BOM 的 UTF-8，老版本记事本也能正确显示中文
$readme = @"
Dota 2 指南订阅清理  v$version
================================

批量取消 Dota 2 游戏内指南（创意工坊）的订阅。

【使用】
1. 先打开并登录 Steam 客户端。
2. 双击 dota2-guide-sweeper.exe。
3. 点"刷新列表"拉取订阅，按版本、更新时间、语言、英雄等筛选，勾选后点"取消订阅"。
4. 取消前会自动备份，误删了可以在"备份与恢复"里重新订阅。

【注意】
- 刷新和取消订阅的那几秒到几分钟里，工具会连着 Steam，这时无法启动 Dota 2；做完就不影响了。
- 第一次运行时 Windows 可能提示"已保护你的电脑"（程序没有付费签名），点"更多信息" → "仍要运行"。
- 需要 Windows 10/11（自带 WebView2）。

【文件】
- dota2-guide-sweeper.exe   程序本体
- steam_api64.dll           Valve Steamworks SDK 的运行库，必须和 exe 放在一起
- LICENSE                   本工具的 MIT 许可（不含 steam_api64.dll，它属于 Valve）

【数据和卸载】
设置、缓存、白名单和备份存在：
  %APPDATA%\io.github.shizzhang0.dota2-guide-sweeper
不想用了：删掉这个文件夹和上面的数据目录即可，不会在系统里留下别的东西。

项目主页：https://github.com/shizzhang0/dota2-guide-sweeper
"@
Set-Content -Path (Join-Path $stage '使用说明.txt') -Value $readme -Encoding utf8BOM

Write-Host "== 压缩为 $zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $stage -DestinationPath $zip

Get-ChildItem $stage | Select-Object Name, Length | Format-Table -AutoSize | Out-String | Write-Host
Write-Host ("完成：{0}（{1:N1} MB）" -f $zip, ((Get-Item $zip).Length / 1MB))
