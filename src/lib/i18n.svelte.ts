/**
 * 界面语言：中文和英文。
 * 默认跟随系统语言（中文系统用中文，其他用英文），在右上角切换后记在 localStorage 里。
 * 后端（Rust）的提示文字也跟着切换，见 api.ts 的 setBackendLanguage。
 */

export type Lang = 'zh' | 'en'

const zh = {
  'app.brand': '指南订阅清理',
  'app.refreshedAgo': '{ago}刷新',
  'app.langLabel': '界面语言',

  'toolbar.search': '搜标题、作者或英雄',
  'toolbar.refreshTitle': '重新从 Steam 拉一遍订阅',
  'toolbar.refresh': '刷新',
  'toolbar.refreshing': '正在刷新…',

  'bar.total': '共 {n} 条',
  'bar.selected': '已选 {n} 条',
  'bar.deselect': '取消选择',
  'bar.unsubscribe': '取消订阅',
  'bar.unsubscribeN': '取消订阅 {n} 条',

  'empty.noMatch': '没搜到相关的指南',
  'empty.noFilterMatch': '没有符合筛选条件的指南',
  'empty.noVersion': '先点“版本”旁边的漏斗选版本',
  'empty.noneInRange': '这些版本下没有指南',
  'empty.loading': '正在读取上次的列表…',
  'empty.none.title': '没有订阅任何指南',
  'empty.none.body': '已经清理干净了。在游戏里订阅了新指南后，可以再刷新看看。',
  'empty.none.button': '重新刷新',
  'empty.first.title': '先从 Steam 读取订阅',
  'empty.first.body': '工具只在刷新和取消订阅时短暂连接 Steam，其余时间不影响启动 Dota 2。',
  'empty.first.button': '刷新列表',

  'action.refresh': '刷新列表',
  'action.unsubscribe': '取消订阅 {n} 条',
  'action.resubscribe': '重新订阅 {n} 条',
  'open.failed': '打开网页失败：{e}',

  'progress.connecting': '正在连接 Steam…',
  'progress.unsubscribe': '正在取消订阅（{done} / {total}）',
  'progress.subscribe': '正在重新订阅（{done} / {total}）',
  'progress.details': '正在获取订阅（{done} / {total}）',
  'progress.names': '正在获取作者名（{done} / {total}）',
  'progress.verify': '核对结果：{text}',
  'progress.noDota': '完成前请勿启动 Dota 2。',

  'dialog.confirm': '取消订阅 {n} 条指南？',
  'dialog.refreshing': '正在刷新列表',
  'dialog.unsubscribing': '正在取消订阅',
  'dialog.resubscribing': '正在重新订阅',
  'dialog.unsubscribed': '已取消订阅 {n} 条指南',
  'dialog.resubscribed': '已重新订阅 {n} 条指南',
  'dialog.unsubscribedPartial': '已取消订阅 {ok} 条，{fail} 条未成功',
  'dialog.resubscribedPartial': '已重新订阅 {ok} 条，{fail} 条未成功',
  'dialog.error': '操作失败',

  'confirm.undoNote': '完成后可在结果中撤销，关闭结果后将无法撤销。',
  'confirm.duration': '预计耗时{d}，期间工具会占用 Steam 连接，无法启动 Dota 2。',
  'confirm.dota': 'Dota 2 正在运行，游戏内的指南列表可能需要重启游戏后才会更新。',
  'confirm.cancel': '先不了',

  'report.aborted': '中途停止了：{r}。没做完的条目没有改动，确认 Steam 正常后可以重新选中再试。',
  'report.failedNote': '未成功的指南仍在订阅中，可稍后重试。',
  'report.failedNoteResub': '未成功的指南尚未恢复订阅，可在游戏中重新订阅。',
  'report.undoHint': '关闭后将无法撤销。',
  'report.backInList': '指南已恢复到列表中。',
  'report.refreshError': '操作后刷新列表失败（{e}），列表是根据结果推算的，建议稍后手动刷新。',
  'report.undo': '撤销',
  'common.ok': '好的',

  'steam.title': '需要先打开 Steam',
  'steam.notRunningAction': '“{a}”要通过 Steam 客户端操作，但 Steam 现在没有运行。',
  'steam.notRunning': '这个工具要通过 Steam 客户端读取和取消订阅，Steam 现在没有运行。',
  'steam.continueAction': '会自动继续“{a}”',
  'steam.continueRefresh': '会自动刷新列表',
  'steam.hint': '点“启动 Steam”，登录好后{c}。你自己打开 Steam 也可以，这里会自动发现。',
  'steam.starting': '正在启动 Steam…',
  'steam.waitingLogin': '等待 Steam 登录…',
  'steam.seconds': '{n} 秒',
  'steam.loginHint': '如果弹出了 Steam 登录窗口，请在那里登录。登录好后{c}。',
  'steam.trayHint': 'Steam 启动后会自动最小化到托盘。',
  'steam.slow': '已经等了 {m} 分钟。请看看 Steam 是否卡在登录窗口、是否处于离线模式，或者网络是否正常。',
  'steam.quit': '退出',
  'steam.launch': '启动 Steam',
  'steam.launching': '正在启动…',

  'filter.button': '筛选版本',
  'filter.buttonChanged': '筛选版本（已改过默认范围）',
  'filter.unknown': '无版本',
  'filter.expand': '展开 {v} 的小版本',
  'filter.collapse': '收起 {v} 的小版本',
  'filter.newest': '最新',
  'filter.reset': '恢复默认',
  'filter.menuLabel': '要清理的版本',
  'facet.hero': '筛选英雄',
  'facet.role': '筛选位置',
  'facet.language': '筛选语言',
  'facet.changed': '{name}（已筛选）',
  'facet.all': '全选',
  'facet.search': '搜英雄',
  'facet.noOption': '没有匹配的',
  'facet.clear': '清除筛选',

  'col.patch': '版本',
  'col.hero': '英雄',
  'col.role': '位置',
  'col.language': '语言',
  'col.title': '指南',
  'col.ownerName': '作者',
  'col.timeUpdated': '更新',
  'col.upvotes': '点赞',
  'table.selectAll': '全选当前列表',
  'table.select': '选择 {t}',
  'table.openTitle': '在浏览器里打开创意工坊页面',
  'table.openLabel': '在浏览器里打开',
  'table.votes': '赞 {u} / 踩 {d}',

  'role.core': '核心',
  'role.support': '辅助',
  'role.offlane': '劣单',
  'role.roamer': '游走',
  'role.jungle': '打野',
}

type Key = keyof typeof zh

const en: Record<Key, string> = {
  'app.brand': 'Guide Sweeper',
  'app.refreshedAgo': 'Refreshed {ago}',
  'app.langLabel': 'Language',

  'toolbar.search': 'Search title, author or hero',
  'toolbar.refreshTitle': 'Reload your subscriptions from Steam',
  'toolbar.refresh': 'Refresh',
  'toolbar.refreshing': 'Refreshing…',

  'bar.total': '{n} {n:guide|guides}',
  'bar.selected': '{n} selected',
  'bar.deselect': 'Clear selection',
  'bar.unsubscribe': 'Unsubscribe',
  'bar.unsubscribeN': 'Unsubscribe {n}',

  'empty.noMatch': 'No guides match your search',
  'empty.noFilterMatch': 'No guides match the filters',
  'empty.noVersion': 'Pick patches with the filter next to “Patch”',
  'empty.noneInRange': 'No guides in these patches',
  'empty.loading': 'Loading your last list…',
  'empty.none.title': 'No subscribed guides',
  'empty.none.body': 'All clean. If you subscribe to new guides in the game, come back and refresh.',
  'empty.none.button': 'Refresh again',
  'empty.first.title': 'Load your subscriptions from Steam',
  'empty.first.body':
    'The tool only connects to Steam briefly while refreshing or unsubscribing. The rest of the time it doesn’t get in the way of launching Dota 2.',
  'empty.first.button': 'Refresh list',

  'action.refresh': 'Refresh list',
  'action.unsubscribe': 'Unsubscribe {n}',
  'action.resubscribe': 'Resubscribe {n}',
  'open.failed': 'Couldn’t open the page: {e}',

  'progress.connecting': 'Connecting to Steam…',
  'progress.unsubscribe': 'Unsubscribing ({done} / {total})',
  'progress.subscribe': 'Resubscribing ({done} / {total})',
  'progress.details': 'Fetching subscriptions ({done} / {total})',
  'progress.names': 'Fetching author names ({done} / {total})',
  'progress.verify': 'Checking results: {text}',
  'progress.noDota': 'Don’t launch Dota 2 until this finishes.',

  'dialog.confirm': 'Unsubscribe from {n} {n:guide|guides}?',
  'dialog.refreshing': 'Refreshing list',
  'dialog.unsubscribing': 'Unsubscribing',
  'dialog.resubscribing': 'Resubscribing',
  'dialog.unsubscribed': 'Unsubscribed from {n} {n:guide|guides}',
  'dialog.resubscribed': 'Resubscribed to {n} {n:guide|guides}',
  'dialog.unsubscribedPartial': 'Unsubscribed from {ok} {ok:guide|guides}, {fail} failed',
  'dialog.resubscribedPartial': 'Resubscribed to {ok} {ok:guide|guides}, {fail} failed',
  'dialog.error': 'Something went wrong',

  'confirm.undoNote': 'You can undo this from the results. Once the results are closed, it can’t be undone.',
  'confirm.duration': 'This takes {d}. Dota 2 can’t be launched while the tool is connected to Steam.',
  'confirm.dota': 'Dota 2 is running. The in-game guide list may not update until the game is restarted.',
  'confirm.cancel': 'Not now',

  'report.aborted': 'Stopped partway: {r}. Guides that weren’t processed are unchanged. Once Steam is working, select them and try again.',
  'report.failedNote': 'Guides that failed are still subscribed. You can try again later.',
  'report.failedNoteResub': 'Guides that failed were not resubscribed. You can resubscribe to them in the game.',
  'report.undoHint': 'This can’t be undone once the dialog is closed.',
  'report.backInList': 'The guides are back in your list.',
  'report.refreshError': 'Couldn’t reload the list afterwards ({e}). The list shown is estimated from the results; refresh later to be sure.',
  'report.undo': 'Undo',
  'common.ok': 'OK',

  'steam.title': 'Steam needs to be running',
  'steam.notRunningAction': '“{a}” goes through the Steam client, but Steam isn’t running.',
  'steam.notRunning': 'This tool reads and removes your subscriptions through the Steam client, but Steam isn’t running.',
  'steam.continueAction': '“{a}” will continue automatically',
  'steam.continueRefresh': 'the list will refresh automatically',
  'steam.hint': 'Click “Start Steam”. Once you’re signed in, {c}. You can also open Steam yourself; this window will notice.',
  'steam.starting': 'Starting Steam…',
  'steam.waitingLogin': 'Waiting for Steam sign-in…',
  'steam.seconds': '{n}s',
  'steam.loginHint': 'If a Steam sign-in window pops up, sign in there. Once you’re signed in, {c}.',
  'steam.trayHint': 'Steam minimizes to the system tray after it starts.',
  'steam.slow': 'It’s been {m} min. Check whether Steam is stuck on the sign-in window, in offline mode, or has no network.',
  'steam.quit': 'Quit',
  'steam.launch': 'Start Steam',
  'steam.launching': 'Starting…',

  'filter.button': 'Filter patches',
  'filter.buttonChanged': 'Filter patches (changed from default)',
  'filter.unknown': 'No patch',
  'filter.expand': 'Show {v} minor patches',
  'filter.collapse': 'Hide {v} minor patches',
  'filter.newest': 'Latest',
  'filter.reset': 'Reset',
  'filter.menuLabel': 'Patches to clean up',
  'facet.hero': 'Filter heroes',
  'facet.role': 'Filter roles',
  'facet.language': 'Filter languages',
  'facet.changed': '{name} (filtered)',
  'facet.all': 'Select all',
  'facet.search': 'Search heroes',
  'facet.noOption': 'No matches',
  'facet.clear': 'Clear filter',

  'col.patch': 'Patch',
  'col.hero': 'Hero',
  'col.role': 'Role',
  'col.language': 'Lang',
  'col.title': 'Guide',
  'col.ownerName': 'Author',
  'col.timeUpdated': 'Updated',
  'col.upvotes': 'Upvotes',
  'table.selectAll': 'Select all in the list',
  'table.select': 'Select {t}',
  'table.openTitle': 'Open the Workshop page in your browser',
  'table.openLabel': 'Open in browser',
  'table.votes': '{u} up / {d} down',

  'role.core': 'Core',
  'role.support': 'Support',
  'role.offlane': 'Offlane',
  'role.roamer': 'Roamer',
  'role.jungle': 'Jungle',
}

const MESSAGES: Record<Lang, Record<Key, string>> = { zh, en }
const STORAGE_KEY = 'lang'

function initialLang(): Lang {
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (saved === 'zh' || saved === 'en') return saved
  } catch {
    // 没有 localStorage（比如单元测试）就看系统语言
  }
  const sys = typeof navigator !== 'undefined' ? navigator.language : ''
  return sys.toLowerCase().startsWith('zh') ? 'zh' : 'en'
}

let current = $state<Lang>(initialLang())

export function lang(): Lang {
  return current
}

export function setLang(l: Lang) {
  current = l
  try {
    localStorage.setItem(STORAGE_KEY, l)
  } catch {
    // 记不住就算了，下次按系统语言
  }
}

/**
 * 英文的单复数：{n:guide|guides} 按参数 n 是不是 1 选前一个或后一个词（数字本身另外写 {n}）。
 * 中文用不到。
 */
const PLACEHOLDER = /\{(\w+)(?::([^|}]*)\|([^}]*))?\}/g

function fill(s: string, params: Record<string, string | number>, keep?: string): string {
  return s.replace(PLACEHOLDER, (m, name: string, one?: string, many?: string) => {
    if (!(name in params)) return m
    if (one !== undefined) return Number(params[name]) === 1 ? one : (many ?? '')
    return name === keep ? m : String(params[name])
  })
}

/** 取当前语言的文字，{name} 换成 params 里的值 */
export function t(key: Key, params: Record<string, string | number> = {}): string {
  return fill(MESSAGES[current][key], params)
}

/**
 * 把带 {n} 的文字拆成数字前后两段，界面里给数字单独加粗：
 * “共 {n} 条” → ['共 ', ' 条']，“{n} guides” → ['', ' guides']
 */
export function tAround(key: Key, params: Record<string, string | number>, name = 'n'): [string, string] {
  const s = fill(MESSAGES[current][key], params, name)
  const i = s.indexOf(`{${name}}`)
  return i < 0 ? [s, ''] : [s.slice(0, i), s.slice(i + name.length + 2)]
}
