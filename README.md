<div align="center">

<img src="src-tauri/icons/icon.svg" width="112" height="112" alt="">

# dota2-guide-sweeper

Unsubscribe from outdated Dota 2 guides in bulk, chosen by patch

[![CI](https://github.com/shizzhang0/dota2-guide-sweeper/actions/workflows/ci.yml/badge.svg)](https://github.com/shizzhang0/dota2-guide-sweeper/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) ![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey.svg)

**English** · [简体中文](README.zh-CN.md)

</div>

The guides you subscribe to pile up in Dota 2's in-game guide list, and after a few patches most of them
are out of date. The Steam website only lets you unsubscribe from them one at a time.

This tool lists your subscribed guides by the patch in their titles and unsubscribes from the old ones in
one go. It works through the Steam client on your computer: no web login, no passwords or cookies, no
changes to game files.

![The guide list with the patch filter open](docs/images/main-en.png)

## Download and run

Windows 10 / 11 (64-bit), with the Steam client installed.

1. Download `dota2-guide-sweeper-<version>-win64.zip` from <https://github.com/shizzhang0/dota2-guide-sweeper/releases>
2. Unzip it anywhere and run `dota2-guide-sweeper.exe`. There is no installer
3. If Steam isn't running or signed in, the tool offers to start it and loads your subscriptions once it is

> [!NOTE]
> **"Windows protected your PC"?** The program isn't code-signed, so SmartScreen may stop it the first
> time. Click **More info → Run anyway**.

To uninstall, delete the tool's folder and `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\`.

## Known limitations

- **Dota 2 can't be launched while the tool is working** (a few seconds to a few minutes): Steam treats
  the tool as Dota 2 until it's done
- If Dota 2 is already running, its guide list may not update until the game is restarted
- The patch comes only from the title: a guide titled with an old patch counts as old even if it has been
  updated since
- If Steam is signed in to a different account than the list was read with, the tool refuses to act
  until you refresh

## Development

[Tauri 2](https://tauri.app/) (Rust) + Svelte 5 + TypeScript. Needs Rust (MSVC toolchain) and Node.js;
running needs a signed-in Steam client.

```powershell
npm install
npm run tauri dev          # run the desktop app
npm run dev                # frontend only, with mock data in the browser
npm run check; npm test    # frontend type check and unit tests
cd src-tauri; cargo test   # backend unit tests
npm run package            # build the portable zip into release-portable\
```

The UI process never connects to Steam. To refresh, unsubscribe or undo, it starts the same exe with
`--steam-worker` as a short-lived child process, because Steam won't launch Dota 2 while a program is
connected as its appid (570). `steam_api64.dll` is embedded in the exe and extracted to the data folder
before the first Steam call. Steamworks notes: [docs/steamworks-notes.md](docs/steamworks-notes.md)
(Chinese).

## License

[MIT](LICENSE). The embedded `steam_api64.dll` is Valve's Steamworks SDK runtime and isn't covered by
it. Not affiliated with Valve; Dota 2 and Steam are trademarks of Valve Corporation.
