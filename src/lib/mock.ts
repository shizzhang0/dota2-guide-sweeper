// 浏览器预览用的假数据，不会打包进 Tauri 运行路径（api.ts 里按需动态加载）
import type { BatchOutcome, CacheFile, Guide, ItemResult, Progress } from './types'

const HEROES = ['Lion', 'Pudge', 'Ogre Magi', 'Bloodseeker', 'Dark Willow', 'Earthshaker', 'Silencer', 'Windranger', 'Zeus', 'Medusa', 'Anti-Mage']
const LANGS = ['english', 'russian', 'schinese', 'english', 'russian', 'ukrainian']
const PATCHES = ['7.42a', '7.42a', '7.41f', '7.41c', '7.42', '7.41a', '7.37e', '7.32c', '7.26c', null]
const ROLES = ['core', 'support', 'offlane', 'core', 'roamer', 'Лідер', null]
const AUTHORS = ['ImmortalFaith', 'HANEY', 'Ueio', 'GreyShark', null]

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
const nowSec = () => Math.floor(Date.now() / 1000)

function fakeGuides(n: number): Guide[] {
  const now = nowSec()
  return Array.from({ length: n }, (_, i) => {
    const hero = HEROES[i % HEROES.length]
    const patch = PATCHES[i % PATCHES.length]
    const role = ROLES[i % ROLES.length]
    const prefix = patch && role ? `${patch} (${role}) ` : ''
    return {
      id: 1_000_000_000 + i * 7919,
      title: `${prefix}示例指南 ${hero} #${i + 1}`,
      owner: String(76561198000000000n + BigInt(i % 23)),
      ownerName: AUTHORS[i % AUTHORS.length],
      tags: ['hero build', hero, LANGS[i % LANGS.length]],
      hero,
      language: LANGS[i % LANGS.length],
      patch,
      role: patch ? role : null,
      timeCreated: now - (i + 30) * 86400 * 9,
      timeUpdated: now - (i % 40) * 86400 * 11,
      timeSubscribed: now - i * 86400 * 3,
      upvotes: (i * 3797) % 42000,
      downvotes: (i * 13) % 1200,
    }
  })
}

const ALL = fakeGuides(120)
// 两条 Steam 查不到详情的（作者删了、被封了）
for (const id of [987_654_321, 987_654_322]) {
  ALL.push({ id, title: '', owner: '', ownerName: null, tags: [], hero: null, language: null, patch: null, role: null,
    timeCreated: 0, timeUpdated: 0, timeSubscribed: 0, upvotes: 0, downvotes: 0 })
}
const subscribed = new Set(ALL.map((g) => g.id))
let fetchedAt = nowSec() - 3600

const ACCOUNT = { steamId: '76561198000000001', name: '示例账号' }
const snapshot = (): CacheFile => ({ fetchedAt, account: ACCOUNT, guides: ALL.filter((g) => subscribed.has(g.id)) })

export function mockCache(): CacheFile | null {
  return snapshot()
}

export async function mockRefresh(onProgress: (p: Progress) => void): Promise<CacheFile> {
  await sleep(300)
  if (!steamLoggedIn()) throw notReady()
  const total = subscribed.size
  for (let done = 0; done < total; done += 50) {
    onProgress({ stage: 'details', done, total })
    await sleep(200)
  }
  onProgress({ stage: 'names', done: 0, total: 23 })
  await sleep(300)
  fetchedAt = nowSec()
  return snapshot()
}

/** 模拟批量操作：每 13 条里有 1 条失败，方便看失败的展示 */
export async function mockBatch(ids: number[], subscribe: boolean, onProgress: (p: Progress) => void): Promise<BatchOutcome> {
  const targets = subscribe ? ids : ids.filter((id) => subscribed.has(id))
  const stage = subscribe ? 'subscribe' : 'unsubscribe'
  const results: ItemResult[] = []
  for (const [i, id] of targets.entries()) {
    onProgress({ stage, done: i, total: targets.length })
    await sleep(60)
    const ok = i % 13 !== 12
    if (ok) subscribe ? subscribed.add(id) : subscribed.delete(id)
    results.push({ id, ok, error: ok ? null : '等待 Steam 响应超时' })
  }
  // 做完后核对：真实情况下等本地订阅列表更新，约 1 秒；列表不重新拉，刷新时间不变
  const okCount = results.filter((r) => r.ok).length
  onProgress({ stage: 'verify', done: 0, total: okCount })
  await sleep(800)
  return {
    results,
    cache: snapshot(),
    aborted: null,
  }
}

// 假的 Steam：一开始没运行，“启动”后 2 秒进程出现，再过 3 秒登录就绪。
// 网址加 ?steam=running 表示打开时 Steam 已经登录好；?steam=login 表示开着但还要 3 秒才登录好；
// ?steam=stuck 表示进程开着但一直连不上（比如 Steam 以管理员身份运行）
const steamParam = new URLSearchParams(location.search).get('steam')
let steamStartedAt: number | null =
  steamParam === 'running' || steamParam === 'stuck'
    ? Date.now() - 10_000
    : steamParam === 'login'
      ? Date.now() - 2_000
      : null
const steamLoggedIn = () => steamParam !== 'stuck' && steamStartedAt !== null && Date.now() - steamStartedAt >= 5000

/** 和后端一样的错误形状：{ message, code } */
function notReady() {
  return steamParam === 'stuck'
    ? { message: '连接 Steam 失败，请确认 Steam 客户端已登录并在运行（SteamError::NoSteamClient）', code: 'steamUnavailable' }
    : { message: 'Steam 客户端没有登录（或处于离线模式），请登录后再试', code: 'steamSignedOut' }
}

export async function mockSteamRunning(): Promise<boolean> {
  return steamStartedAt !== null && Date.now() - steamStartedAt > 2000
}

export async function mockLaunchSteam(): Promise<void> {
  steamStartedAt ??= Date.now()
}

export async function mockSteamReady() {
  if (!steamLoggedIn()) throw notReady()
  return ACCOUNT
}

/** 浏览器里退不了，重新加载页面代替（假的 Steam 会回到没运行的状态） */
export async function mockQuit(): Promise<void> {
  location.reload()
}
