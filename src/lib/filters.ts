import { heroName } from './heroes'
import type { Guide } from './types'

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

/** 标题里没有版本号的指南在版本筛选里的值 */
export const NO_VERSION = 'none'

/** 指南在版本筛选里的值：完整版本号（带小版本字母，比如 7.42a），没有版本号的是 NO_VERSION */
export function versionKey(g: Guide): string {
  return g.patch ?? NO_VERSION
}

/** 清理范围：选中的版本（按小版本选，NO_VERSION 表示标题里没有版本号的） */
export function inVersions(g: Guide, versions: ReadonlySet<string>): boolean {
  return versions.has(versionKey(g))
}

/** 关键词在标题、作者、英雄（中英文名都行）里搜，不区分大小写；空关键词都算匹配 */
export function matchesKeyword(g: Guide, keyword: string): boolean {
  const kw = keyword.trim().toLowerCase()
  if (!kw) return true
  const hay = [g.title, g.ownerName ?? '', g.hero ?? '', g.hero ? heroName(g.hero) : ''].join('\n').toLowerCase()
  return hay.includes(kw)
}

export interface Facet {
  value: string
  count: number
}

/** 一个大版本和它下面的小版本 */
export interface PatchGroup {
  major: string
  count: number
  /** 从新到旧（7.41f … 7.41a, 7.41）；不带字母的就是大版本刚出时的那个版本，最旧，放最后 */
  minors: Facet[]
}

/** 列表里出现过的版本，按大版本分组，从新到旧，跳过没有版本号的 */
export function patchGroups(guides: readonly Guide[]): PatchGroup[] {
  const groups = new Map<string, Map<string, number>>()
  for (const g of guides) {
    const major = patchMajor(g.patch)
    if (!major || !g.patch) continue
    const minors = groups.get(major) ?? new Map<string, number>()
    minors.set(g.patch, (minors.get(g.patch) ?? 0) + 1)
    groups.set(major, minors)
  }
  return [...groups]
    .map(([major, minors]) => ({
      major,
      count: [...minors.values()].reduce((a, b) => a + b, 0),
      minors: [...minors]
        .map(([value, count]) => ({ value, count }))
        .sort((a, b) => (a.value === major ? 1 : b.value === major ? -1 : b.value.localeCompare(a.value))),
    }))
    .sort((a, b) => compareMajor(b.major, a.major))
}

export interface DefaultVersions {
  /** 默认选中的版本（小版本），从新到旧 */
  versions: string[]
  /** 最新版本还只有 a 小版本，所以上一个版本也先保留 */
  keptPrevious: boolean
}

/**
 * 默认的清理范围：除最新的大版本外都清理（它下面的小版本全选），没有版本号的不清理。
 * 但大版本刚出时（最新版本还只出到 a，比如只有 7.42 / 7.42a），
 * 很多作者还没来得及更新，上一个版本的指南也先保留。
 */
export function defaultVersions(guides: readonly Guide[]): DefaultVersions {
  const groups = patchGroups(guides)
  if (groups.length < 2) return { versions: [], keptPrevious: false }
  const newest = groups[0]
  const fresh = !newest.minors.some((m) => m.value.slice(newest.major.length) > 'a')
  const leaves = (gs: PatchGroup[]) => gs.flatMap((g) => g.minors.map((m) => m.value))
  return fresh
    ? { versions: leaves(groups.slice(2)), keptPrevious: true }
    : { versions: leaves(groups.slice(1)), keptPrevious: false }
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
