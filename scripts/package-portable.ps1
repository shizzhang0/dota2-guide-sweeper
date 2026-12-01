# 打包绿色版：编译 release → 收集 exe、LICENSE、README → 压成 zip
# steam_api64.dll 已经编进 exe 里（见 src-tauri/src/steam_dll.rs），不用单独带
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
if (-not (Test-Path $exe)) { throw "找不到 $exe" }

Write-Host "== 收集文件到 $stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null
# 说明文档直接用仓库的 README（英文 README.md、中文 README.zh-CN.md）
Copy-Item $exe, (Join-Path $root 'LICENSE'), (Join-Path $root 'README.md'), (Join-Path $root 'README.zh-CN.md') $stage

Write-Host "== 压缩为 $zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $stage -DestinationPath $zip

Get-ChildItem $stage | Select-Object Name, Length | Format-Table -AutoSize | Out-String | Write-Host
Write-Host ("完成：{0}（{1:N1} MB）" -f $zip, ((Get-Item $zip).Length / 1MB))
