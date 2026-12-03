<p align="center">
  <img src="src-tauri/icons/icon.svg" width="96" alt="">
</p>

<h1 align="center">dota2-guide-sweeper</h1>

<p align="center">
  A small Windows desktop tool for bulk-unsubscribing from Dota 2 in-game guides (Workshop <code>IntegratedGuide</code> items)<br>
  Works through your local Steam client · no web login, never touches passwords or cookies
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/platform-Windows-lightgrey.svg" alt="Platform: Windows">
</p>

<p align="center">English · <a href="README.zh-CN.md">简体中文</a></p>

## Why

The Steam website only lets you unsubscribe from guides one at a time. After a few major patches, most of your
subscribed guides are outdated. This tool lists them by patch and removes the old ones in one go.

## Status

| Milestone | Scope | Status |
|---|---|---|
| M0 | Steamworks feasibility check (notes in [docs/steamworks-notes.md](docs/steamworks-notes.md), Chinese) | ✅ |
| M1 | Tauri skeleton, Steam worker protocol, list refresh, table | ✅ |
| M2 | Filtering, selection, parsing patch and role from titles, author names | ✅ |
| M3 | Unsubscribing with progress and a result report | ✅ |
| M4 | Portable build, edge-case handling | ✅ |
| M5 | Chinese and English UI | ✅ |

## Usage

It's a portable app, no installer: unzip `dota2-guide-sweeper-<version>-win64.zip` and double-click `dota2-guide-sweeper.exe`.

The tool reads and removes subscriptions through the Steam client. Every time it opens, it first checks that Steam is
running and signed in. If not, you can only choose "Start Steam" or "Quit"; once Steam is signed in, the list refreshes
automatically. The same happens if Steam is closed while the tool is open.

1. On launch the tool pulls your subscriptions from Steam. If you change subscriptions elsewhere while it's open,
   click "Refresh" next to the search box.
2. The filter icon next to the "Patch" column header picks which patches to clean up (detected from guide titles).
   It turns gold once you change the default. It's a multi-select;
   guides from the checked patches are listed. Click the small arrow next to a patch to expand its letter patches
   (e.g. 7.41a … 7.41f) and pick only some of them; the patch then shows as partly checked.
   By default every patch except the latest is checked. When the latest patch is brand new (only at "a", e.g. 7.42a),
   the previous patch is kept too.
   Guides without a patch number in the title are under "No patch" at the bottom, unchecked by default.
   Guides Steam has no details for (deleted or banned) show as "Details unavailable" and are also under "No patch"; you can still unsubscribe from them.
   The Hero, Role and Lang headers have filter icons too, to show only some of them.
   Like the search box they only change what's shown; guides you already checked stay checked.
3. Check the guides to unsubscribe from. The header checkbox selects all, then uncheck the ones you want to keep;
   hold Shift to select a range.
4. Click "Unsubscribe". The result dialog has an "Undo" button that resubscribes what was just removed;
   once you close the result, it can't be undone.

- Requires Windows 10/11 (WebView2 is built in). It's a single exe; nothing else needs to sit next to it.
- The app isn't code-signed. On first run Windows may show "Windows protected your PC"; click "More info" → "Run anyway".
- The UI is available in Chinese and English. It follows your system language; switch it at the top right.
- Only one window can be open at a time; opening it again brings the existing window to the front.
- While refreshing or unsubscribing (a few seconds to a few minutes), the tool is connected to Steam and Dota 2 can't
  be launched. Once it's done, it doesn't get in the way.
- The cache lives in `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\`.
  To remove the tool, delete its folder and this data folder; nothing else is left on your system.

Project page: <https://github.com/shizzhang0/dota2-guide-sweeper>

## How it works

- Reads and changes subscriptions through the local Steam client (Steamworks `ISteamUGC`, appid 570). No web login,
  no passwords or cookies.
- The UI process **never connects to Steam**. Only for refreshing or unsubscribing does it start the same exe with
  `--steam-worker` as a child process, which exits as soon as it's done. Reason: while a program is connected to Steam
  as appid 570, Steam thinks Dota 2 is running and won't launch it.
- Data lives in `%APPDATA%\io.github.shizzhang0.dota2-guide-sweeper\`:
  `cache.json` is the last fetched list, and `steam-<hash>\steam_api64.dll` is extracted from the exe the first time the tool
  connects to Steam (if a new version of the tool bundles a different dll, it goes into a new folder and the old one is removed). The `backups\` folder and `whitelist.json` from older versions are no longer
  used and can be deleted.
- Bulk unsubscribe: unsubscribe one by one (each failure retried twice) → fetch the list again and verify that every
  guide was really removed. It stops if Steam disconnects or 3 guides fail in a row, leaving the rest untouched.
- The list remembers which Steam account it belongs to; if a different account is signed in, the tool refuses to act,
  so switching accounts can't lead to mistakes.
- Cleanup only: subscribe to new guides in the game. Resubscribing is only used for "Undo".
- Only guides are listed. Other Dota 2 Workshop subscriptions, such as Arcade custom games, are left alone.

## Development

Requires Rust (MSVC toolchain), Node.js and WebView2 (built into Windows 11). Running it needs a signed-in Steam client.

```powershell
npm install
npm run tauri dev      # run the desktop app
npm run dev            # frontend only; opened in a browser it uses mock data, handy for UI work
npm run check          # frontend type check
npm test               # frontend unit tests (cleanup range, time formatting, hero names)
cd src-tauri; cargo test   # backend unit tests (title parsing, message language)
npm run package        # build the portable zip into release-portable\
```

`steam_api64.dll` is embedded in the exe (`src-tauri/build.rs` finds it, `src-tauri/src/steam_dll.rs` extracts it).
It's delay-loaded, so the exe starts without it; the Steam worker extracts it to the data folder and loads it right
before the first Steam API call. The UI process never loads it.

To test the Steam worker on its own:

```powershell
'{"op":"list"}' | .\src-tauri\target\debug\dota2-guide-sweeper.exe --steam-worker
```

## Layout

```
src/                  frontend (Svelte 5 + TypeScript)
  lib/i18n.svelte.ts  UI strings (Chinese / English) and language switching
  lib/heroes.ts       hero English name → official Chinese name
  lib/filters.ts      pure functions for cleanup range, default selection, column filters, Shift range select (unit tested)
  lib/VersionFilter.svelte / ColumnFilter.svelte / GuideTable.svelte / SteamDialog.svelte / Modal.svelte
src-tauri/src/
  main.rs             entry point: UI or Steam worker, depending on --steam-worker
  worker.rs           Steam worker: connects to Steam, runs the request, emits events
  worker_client.rs    UI side: starts the worker and reads its events
  protocol.rs         request / event types shared by both processes
  guide.rs            guide data; hero and language from tags, patch and role from titles
  cache.rs            list cache
  steam.rs            Steam / Dota 2 process checks, finding and starting Steam via the registry
  steam_dll.rs        steam_api64.dll embedded in the exe, extracted and loaded before the first Steam call
  i18n.rs             language of backend messages (tr! macro), follows the UI
docs/                 test notes (Chinese)
scripts/package-portable.ps1   portable build script
```

## License

[MIT](LICENSE) © Timothy

The `steam_api64.dll` embedded in the exe is the Valve Steamworks SDK runtime. It isn't part of this project
and isn't covered by the MIT license.
