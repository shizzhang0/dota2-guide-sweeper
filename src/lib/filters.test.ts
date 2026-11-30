import { describe, expect, it } from 'vitest'
import {
  compareMajor,
  defaultCutoff,
  inRange,
  matchesKeyword,
  patchMajor,
  patchMajors,
  rangeIds,
} from './filters'
import type { Guide } from './types'

const NOW = 1_800_000_000
const DAY = 86400

function guide(id: number, over: Partial<Guide> = {}): Guide {
  return {
    id,
    title: `guide ${id}`,
    owner: '76561198000000000',
    ownerName: 'Someone',
    tags: [],
    hero: 'Lion',
    language: 'english',
    patch: '7.42a',
    role: 'core',
    timeCreated: NOW - 400 * DAY,
    timeUpdated: NOW - 10 * DAY,
    timeSubscribed: NOW - 5 * DAY,
    upvotes: 0,
    downvotes: 0,
    ...over,
  }
}

describe('patchMajor / compareMajor', () => {
  it('取大版本号', () => {
    expect(patchMajor('7.42a')).toBe('7.42')
    expect(patchMajor('7.42')).toBe('7.42')
    expect(patchMajor(null)).toBeNull()
  })
  it('按数字比较，不按字符串', () => {
    expect(compareMajor('7.9', '7.10')).toBeLessThan(0)
    expect(compareMajor('7.42', '7.41')).toBeGreaterThan(0)
    expect(compareMajor('6.88', '7.00')).toBeLessThan(0)
    expect(compareMajor('7.42', '7.42')).toBe(0)
  })
})

describe('inRange', () => {
  const r = { cutoff: '7.40', includeUnknown: false }
  it('分界版本及更早的算进来', () => {
    expect(inRange(guide(1, { patch: '7.40c' }), r)).toBe(true)
    expect(inRange(guide(1, { patch: '7.9' }), r)).toBe(true)
    expect(inRange(guide(1, { patch: '7.41f' }), r)).toBe(false)
  })
  it('没有版本号的只在勾选时算进来', () => {
    expect(inRange(guide(1, { patch: null }), r)).toBe(false)
    expect(inRange(guide(1, { patch: null }), { ...r, includeUnknown: true })).toBe(true)
  })
  it('没有分界时只看没有版本号的', () => {
    expect(inRange(guide(1, { patch: '7.20' }), { cutoff: null, includeUnknown: true })).toBe(false)
  })
})

describe('matchesKeyword', () => {
  const g = guide(1, { title: 'MOUZ Lion', ownerName: 'ImmortalFaith', hero: 'Lion' })
  it('匹配标题、作者、英雄中英文名，不区分大小写', () => {
    expect(matchesKeyword(g, 'mouz')).toBe(true)
    expect(matchesKeyword(g, ' immortal ')).toBe(true)
    expect(matchesKeyword(g, '莱恩')).toBe(true)
    expect(matchesKeyword(g, 'pudge')).toBe(false)
    expect(matchesKeyword(g, '')).toBe(true)
  })
})

describe('patchMajors', () => {
  it('大版本从新到旧，带数量，跳过没有版本号的', () => {
    const gs = [guide(1, { patch: '7.42a' }), guide(2, { patch: '7.9' }), guide(3, { patch: '7.42' }), guide(4, { patch: null })]
    expect(patchMajors(gs)).toEqual([
      { value: '7.42', count: 2 },
      { value: '7.9', count: 1 },
    ])
  })
})

describe('defaultCutoff', () => {
  const gs = (...patches: (string | null)[]) => patches.map((p, i) => guide(i, { patch: p }))
  it('最新版本出到 b 以后：除最新版本外都清理', () => {
    expect(defaultCutoff(gs('7.42b', '7.42a', '7.41f', '7.40c'))).toEqual({ cutoff: '7.41', keptPrevious: false })
  })
  it('最新版本还只有 a：上一个版本也保留', () => {
    expect(defaultCutoff(gs('7.42a', '7.42', '7.41f', '7.40c', '7.37'))).toEqual({ cutoff: '7.40', keptPrevious: true })
  })
  it('只有两个版本且最新的刚出：先都不清理', () => {
    expect(defaultCutoff(gs('7.42a', '7.41f'))).toEqual({ cutoff: null, keptPrevious: true })
  })
  it('只有一个版本：不清理', () => {
    expect(defaultCutoff(gs('7.42a', null))).toEqual({ cutoff: null, keptPrevious: false })
  })
})

describe('rangeIds', () => {
  const order = [10, 20, 30, 40, 50]
  it('正向和反向', () => {
    expect(rangeIds(order, 20, 40)).toEqual([20, 30, 40])
    expect(rangeIds(order, 40, 20)).toEqual([20, 30, 40])
  })
  it('没有锚点或锚点被筛掉时只选目标', () => {
    expect(rangeIds(order, null, 30)).toEqual([30])
    expect(rangeIds(order, 99, 30)).toEqual([30])
  })
  it('目标不在列表里时为空', () => {
    expect(rangeIds(order, 20, 99)).toEqual([])
  })
})
