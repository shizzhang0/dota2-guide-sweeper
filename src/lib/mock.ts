// 浏览器预览用的假数据，不会打包进 Tauri 运行路径（api.ts 里按需动态加载）
import type { BackupFile, BackupInfo, BatchOutcome, CacheFile, Guide, ItemResult, Progress } from './types'

const HEROES = ['Lion', 'Pudge', 'Ogre Magi', 'Bloodseeker', 'Dark Willow', 'Earthshaker', 'Silencer', 'Windranger', 'Zeus', 'Medusa', 'Anti-Mage']
const LANGS = ['english', 'russian', 'schinese', 'english', 'russian', 'ukrainian']
const PATCHES = ['7.42a', '7.42a', '7.41f', '7.41c', '7.37e', '7.32c', '7.26c', null]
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
const subscribed = new Set(ALL.map((g) => g.id))
let fetchedAt = nowSec() - 3600
const backups: BackupFile[] = []

const ACCOUNT = { steamId: '76561198000000001', name: '示例账号' }
const snapshot = (): CacheFile => ({ fetchedAt, account: ACCOUNT, guides: ALL.filter((g) => subscribed.has(g.id)) })

export function mockCache(): CacheFile | null {
  return snapshot()
}

export async function mockRefresh(onProgress: (p: Progress) => void): Promise<CacheFile> {
  await sleep(300)
  if (!steamLoggedIn()) throw new Error(NOT_LOGGED_IN)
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
  let backup: BackupInfo | null = null
  if (!subscribe) {
    const createdAt = nowSec()
    backups.unshift({ version: 1, createdAt, account: ACCOUNT, guides: ALL.filter((g) => targets.includes(g.id)) })
    backup = { name: `backup-${createdAt}.json`, createdAt, count: targets.length, account: ACCOUNT }
  }
  const stage = subscribe ? 'subscribe' : 'unsubscribe'
  const results: ItemResult[] = []
  for (const [i, id] of targets.entries()) {
    onProgress({ stage, done: i, total: targets.length })
    await sleep(60)
    const ok = i % 13 !== 12
    if (ok) subscribe ? subscribed.add(id) : subscribed.delete(id)
    results.push({ id, ok, error: ok ? null : '等待 Steam 响应超时' })
  }
  await mockRefresh(onProgress)
  return {
    results,
    backup,
    cache: snapshot(),
    refreshError: null,
    aborted: null,
  }
}

export async function mockListBackups(): Promise<BackupInfo[]> {
  return backups.map((b) => ({
    name: `backup-${b.createdAt}.json`,
    createdAt: b.createdAt,
    count: b.guides.length,
    account: b.account,
  }))
}

export async function mockLoadBackup(name: string): Promise<BackupFile> {
  const b = backups.find((x) => `backup-${x.createdAt}.json` === name)
  if (!b) throw new Error(`找不到备份 ${name}`)
  return b
}

// 假的 Steam：一开始没运行，“启动”后 2 秒进程出现，再过 3 秒登录就绪。
// 网址加 ?steam=running 表示打开时 Steam 已经登录好；?steam=login 表示开着但还要 3 秒才登录好
const NOT_LOGGED_IN = 'Steam 客户端没有登录（或处于离线模式），请登录后再试'
const steamParam = new URLSearchParams(location.search).get('steam')
let steamStartedAt: number | null =
  steamParam === 'running' ? Date.now() - 10_000 : steamParam === 'login' ? Date.now() - 2_000 : null
const steamLoggedIn = () => steamStartedAt !== null && Date.now() - steamStartedAt >= 5000

export async function mockSteamRunning(): Promise<boolean> {
  return steamStartedAt !== null && Date.now() - steamStartedAt > 2000
}

export async function mockLaunchSteam(): Promise<void> {
  steamStartedAt ??= Date.now()
}

export async function mockSteamReady() {
  if (!steamLoggedIn()) throw new Error(NOT_LOGGED_IN)
  return ACCOUNT
}

/** 浏览器里退不了，重新加载页面代替（假的 Steam 会回到没运行的状态） */
export async function mockQuit(): Promise<void> {
  location.reload()
}
