import { heroName } from './heroes'
import type { Guide } from './types'

/**
 * 清理范围：标题里的大版本不新于 cutoff 的指南（如 "7.40" 表示 7.40 及更早）。
 * 标题里没有版本号的没法按版本判断，只有 includeUnknown 时才算进来。
 */
export interface Range {
  /** null 表示不按版本清理（比如所有指南都是最新版本） */
  cutoff: string | null
  includeUnknown: boolean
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

export function inRange(g: Guide, r: Range): boolean {
  const major = patchMajor(g.patch)
  if (!major) return r.includeUnknown
  return r.cutoff !== null && compareMajor(major, r.cutoff) <= 0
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

/** 列表里出现过的大版本号及数量，从新到旧 */
export function patchMajors(guides: readonly Guide[]): Facet[] {
  const counts = new Map<string, number>()
  for (const g of guides) {
    const m = patchMajor(g.patch)
    if (m) counts.set(m, (counts.get(m) ?? 0) + 1)
  }
  return [...counts]
    .map(([value, count]) => ({ value, count }))
    .sort((a, b) => compareMajor(b.value, a.value))
}

export interface DefaultCutoff {
  cutoff: string | null
  /** 最新版本还只有 a 小版本，所以上一个版本也先保留 */
  keptPrevious: boolean
}

/**
 * 默认的清理分界：除最新版本外都清理。
 * 但大版本刚出时（最新版本还只出到 a，比如只有 7.42 / 7.42a），
 * 很多作者还没来得及更新，上一个版本的指南也先保留。
 */
export function defaultCutoff(guides: readonly Guide[]): DefaultCutoff {
  const majors = patchMajors(guides).map((m) => m.value)
  if (majors.length < 2) return { cutoff: null, keptPrevious: false }
  const newest = majors[0]
  const fresh = !guides.some((g) => {
    const m = g.patch?.match(/^(\d+\.\d+)([a-z])$/)
    return !!m && m[1] === newest && m[2] > 'a'
  })
  if (fresh) {
    return majors.length > 2 ? { cutoff: majors[2], keptPrevious: true } : { cutoff: null, keptPrevious: true }
  }
  return { cutoff: majors[1], keptPrevious: false }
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
