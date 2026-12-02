import { describe, expect, it } from 'vitest'
import {
  BLANK,
  compareMajor,
  facetOptions,
  passesFacets,
  defaultVersions,
  inVersions,
  NO_VERSION,
  matchesKeyword,
  patchGroups,
  patchMajor,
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

describe('inVersions', () => {
  const v = new Set(['7.40c', '7.41'])
  it('按小版本算', () => {
    expect(inVersions(guide(1, { patch: '7.40c' }), v)).toBe(true)
    expect(inVersions(guide(1, { patch: '7.40b' }), v)).toBe(false)
    expect(inVersions(guide(1, { patch: '7.41' }), v)).toBe(true)
    expect(inVersions(guide(1, { patch: '7.41f' }), v)).toBe(false)
  })
  it('没有版本号的只在选了“无版本”时算进来', () => {
    expect(inVersions(guide(1, { patch: null }), v)).toBe(false)
    expect(inVersions(guide(1, { patch: null }), new Set([NO_VERSION]))).toBe(true)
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

describe('patchGroups', () => {
  it('按大版本分组，从新到旧；小版本从新到旧，不带字母的最旧、放最后；跳过没有版本号的', () => {
    const gs = ['7.42a', '7.9', '7.42', '7.42c', '7.42a', null].map((p, i) => guide(i, { patch: p }))
    expect(patchGroups(gs)).toEqual([
      {
        major: '7.42',
        count: 4,
        minors: [
          { value: '7.42c', count: 1 },
          { value: '7.42a', count: 2 },
          { value: '7.42', count: 1 },
        ],
      },
      { major: '7.9', count: 1, minors: [{ value: '7.9', count: 1 }] },
    ])
  })
})

describe('defaultVersions', () => {
  const gs = (...patches: (string | null)[]) => patches.map((p, i) => guide(i, { patch: p }))
  it('最新版本出到 b 以后：除最新版本外都清理，小版本全选', () => {
    expect(defaultVersions(gs('7.42b', '7.42a', '7.41f', '7.41', '7.40c', null))).toEqual({
      versions: ['7.41f', '7.41', '7.40c'],
      keptPrevious: false,
    })
  })
  it('最新版本还只有 a：上一个版本也保留', () => {
    expect(defaultVersions(gs('7.42a', '7.42', '7.41f', '7.40c', '7.37'))).toEqual({ versions: ['7.40c', '7.37'], keptPrevious: true })
  })
  it('只有两个版本且最新的刚出：先都不清理', () => {
    expect(defaultVersions(gs('7.42a', '7.41f'))).toEqual({ versions: [], keptPrevious: true })
  })
  it('只有一个版本：不清理', () => {
    expect(defaultVersions(gs('7.42a', null))).toEqual({ versions: [], keptPrevious: false })
  })
})

describe('facetOptions / passesFacets', () => {
  const gs = [
    guide(1, { hero: 'Lion' }),
    guide(2, { hero: 'Pudge' }),
    guide(3, { hero: 'Lion' }),
    guide(4, { hero: null }),
    guide(5, { hero: 'Axe' }),
  ]
  it('多的在前，一样多按名字，没有值的放最后', () => {
    expect(facetOptions(gs, 'hero')).toEqual([
      { value: 'Lion', count: 2 },
      { value: 'Axe', count: 1 },
      { value: 'Pudge', count: 1 },
      { value: BLANK, count: 1 },
    ])
  })
  it('被取消勾选的值筛掉，没有值的也能单独筛掉', () => {
    const none = new Set<string>()
    const hidden = { hero: new Set(['Lion', BLANK]), role: none, language: none }
    expect(gs.filter((g) => passesFacets(g, hidden)).map((g) => g.id)).toEqual([2, 5])
    expect(passesFacets(guide(9, { role: 'support' }), { hero: none, role: new Set(['core']), language: none })).toBe(true)
    expect(passesFacets(guide(9, { role: 'core' }), { hero: none, role: new Set(['core']), language: none })).toBe(false)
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
