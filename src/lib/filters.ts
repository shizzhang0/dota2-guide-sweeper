import { heroName } from './heroes'
import type { Guide } from './types'

/** 位置筛选里代表“标题里没有位置”的值 */
export const ROLE_NONE = '__none__'

export type PatchFilter =
  | { kind: 'any' }
  /** 大版本不新于 major（如 "7.40" 表示 7.40 及更早），没有版本号的不算 */
  | { kind: 'upTo'; major: string }
  /** 标题里没有版本号 */
  | { kind: 'unknown' }

export type WhitelistFilter = 'all' | 'only' | 'exclude'

export interface Filters {
  /** 在标题、作者、英雄（中英文名都行）里搜，不区分大小写 */
  keyword: string
  /** 空数组表示不限 */
  heroes: string[]
  languages: string[]
  /** 位置代码；ROLE_NONE 表示没有位置 */
  roles: string[]
  patch: PatchFilter
  /** 超过 N 天没更新；null 表示不限 */
  staleDays: number | null
  whitelist: WhitelistFilter
}

export function emptyFilters(): Filters {
  return {
    keyword: '',
    heroes: [],
    languages: [],
    roles: [],
    patch: { kind: 'any' },
    staleDays: null,
    whitelist: 'all',
  }
}

export function isEmpty(f: Filters): boolean {
  return (
    f.keyword.trim() === '' &&
    f.heroes.length === 0 &&
    f.languages.length === 0 &&
    f.roles.length === 0 &&
    f.patch.kind === 'any' &&
    f.staleDays === null &&
    f.whitelist === 'all'
  )
}

/** "7.42a" → "7.42" */
export function patchMajor(patch: string | null): string | null {
  const m = patch?.match(/^(\d+)\.(\d+)/)
  return m ? `${m[1]}.${m[2]}` : null
}

/** 比较两个大版本号："7.9" < "7.10" < "7.42" */
export function compareMajor(a: string, b: string): number {
  const [a1, a2] = a.split('.').map(Number)
  const [b1, b2] = b.split('.').map(Number)
  return a1 - b1 || a2 - b2
}

export function matches(g: Guide, f: Filters, whitelist: ReadonlySet<number>, nowSec: number): boolean {
  const kw = f.keyword.trim().toLowerCase()
  if (kw) {
    const hay = [g.title, g.ownerName ?? '', g.hero ?? '', g.hero ? heroName(g.hero) : ''].join('\n').toLowerCase()
    if (!hay.includes(kw)) return false
  }
  if (f.heroes.length && !(g.hero && f.heroes.includes(g.hero))) return false
  if (f.languages.length && !(g.language && f.languages.includes(g.language))) return false
  if (f.roles.length && !f.roles.includes(g.role ?? ROLE_NONE)) return false

  const major = patchMajor(g.patch)
  if (f.patch.kind === 'upTo' && !(major && compareMajor(major, f.patch.major) <= 0)) return false
  if (f.patch.kind === 'unknown' && major) return false

  if (f.staleDays !== null && nowSec - g.timeUpdated < f.staleDays * 86400) return false

  const listed = whitelist.has(g.id)
  if (f.whitelist === 'only' && !listed) return false
  if (f.whitelist === 'exclude' && listed) return false
  return true
}

export function applyFilters(
  guides: readonly Guide[],
  f: Filters,
  whitelist: ReadonlySet<number>,
  nowSec: number,
): Guide[] {
  return guides.filter((g) => matches(g, f, whitelist, nowSec))
}

export interface Facet {
  value: string
  count: number
}

/** 统计某个字段的取值和数量，按数量从多到少，数量相同按值排序 */
export function facet(guides: readonly Guide[], pick: (g: Guide) => string | null): Facet[] {
  const counts = new Map<string, number>()
  for (const g of guides) {
    const v = pick(g)
    if (v !== null) counts.set(v, (counts.get(v) ?? 0) + 1)
  }
  return [...counts]
    .map(([value, count]) => ({ value, count }))
    .sort((a, b) => b.count - a.count || a.value.localeCompare(b.value))
}

/** 列表里出现过的大版本号，从新到旧 */
export function patchMajors(guides: readonly Guide[]): Facet[] {
  return facet(guides, (g) => patchMajor(g.patch)).sort((a, b) => compareMajor(b.value, a.value))
}

export type Freshness = 'fresh' | 'mid' | 'stale'

/**
 * 指南版本的新旧，相对列表里最新的大版本 newest：
 * 同一个大版本算新，落后一个算一般，落后两个及以上（或主版本号不同）算过时。
 */
export function patchFreshness(major: string, newest: string): Freshness {
  const [m1, m2] = major.split('.').map(Number)
  const [n1, n2] = newest.split('.').map(Number)
  const behind = m1 === n1 ? n2 - m2 : Infinity
  return behind <= 0 ? 'fresh' : behind === 1 ? 'mid' : 'stale'
}

/** “多久没更新”的选项（天） */
export const STALE_OPTIONS: { days: number; label: string }[] = [
  { days: 90, label: '3 个月' },
  { days: 180, label: '半年' },
  { days: 365, label: '1 年' },
  { days: 730, label: '2 年' },
]

export type FilterKey = 'keyword' | 'patch' | 'staleDays' | 'languages' | 'roles' | 'heroes' | 'whitelist'

/** 当前生效的筛选条件，给列表上方的标签用；label 是“条件名”，value 是取值的说明 */
export function activeFilters(
  f: Filters,
  names: { language: (v: string) => string; role: (v: string) => string },
): { key: FilterKey; label: string; value: string }[] {
  const out: { key: FilterKey; label: string; value: string }[] = []
  const kw = f.keyword.trim()
  if (kw) out.push({ key: 'keyword', label: '关键词', value: kw })
  if (f.patch.kind === 'upTo') out.push({ key: 'patch', label: '版本', value: `${f.patch.major} 及更早` })
  if (f.patch.kind === 'unknown') out.push({ key: 'patch', label: '版本', value: '没有版本号' })
  if (f.staleDays !== null) {
    const o = STALE_OPTIONS.find((x) => x.days === f.staleDays)
    out.push({ key: 'staleDays', label: '没更新', value: o ? `${o.label}以上` : `${f.staleDays} 天以上` })
  }
  if (f.languages.length) out.push({ key: 'languages', label: '语言', value: f.languages.map(names.language).join('、') })
  if (f.roles.length) out.push({ key: 'roles', label: '位置', value: f.roles.map(names.role).join('、') })
  if (f.heroes.length) out.push({ key: 'heroes', label: '英雄', value: f.heroes.map(heroName).join('、') })
  if (f.whitelist === 'only') out.push({ key: 'whitelist', label: '白名单', value: '只看' })
  if (f.whitelist === 'exclude') out.push({ key: 'whitelist', label: '白名单', value: '排除' })
  return out
}

/** 去掉一个筛选条件，其余不变 */
export function clearFilter(f: Filters, key: FilterKey): Filters {
  return { ...f, [key]: emptyFilters()[key] }
}

/**
 * Shift 连选：返回 order 中从 anchor 到 target（含两端）的 id。
 * anchor 不在 order 里（比如被筛掉了）时只返回 target。
 */
export function rangeIds(order: readonly number[], anchor: number | null, target: number): number[] {
  const to = order.indexOf(target)
  const from = anchor === null ? -1 : order.indexOf(anchor)
  if (to < 0) return []
  if (from < 0) return [target]
  const [lo, hi] = from < to ? [from, to] : [to, from]
  return order.slice(lo, hi + 1)
}
