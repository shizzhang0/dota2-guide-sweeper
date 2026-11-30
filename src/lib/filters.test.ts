import { describe, expect, it } from 'vitest'
import {
  applyFilters,
  compareMajor,
  emptyFilters,
  facet,
  isEmpty,
  patchMajor,
  patchMajors,
  activeFilters,
  clearFilter,
  patchFreshness,
  rangeIds,
  ROLE_NONE,
  type Filters,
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

const ids = (gs: Guide[]) => gs.map((g) => g.id)
const run = (gs: Guide[], f: Partial<Filters>, wl: number[] = []) =>
  ids(applyFilters(gs, { ...emptyFilters(), ...f }, new Set(wl), NOW))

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

describe('applyFilters', () => {
  const gs = [
    guide(1, { hero: 'Lion', language: 'english', patch: '7.42a', role: 'support', title: 'MOUZ Lion', ownerName: 'ImmortalFaith' }),
    guide(2, { hero: 'Pudge', language: 'russian', patch: '7.26c', role: 'core', timeUpdated: NOW - 400 * DAY }),
    guide(3, { hero: 'Lion', language: 'schinese', patch: null, role: null, title: '狮子' }),
    guide(4, { hero: 'Zeus', language: 'russian', patch: '7.41f', role: 'Лідер' }),
  ]

  it('空筛选返回全部', () => {
    expect(isEmpty(emptyFilters())).toBe(true)
    expect(run(gs, {})).toEqual([1, 2, 3, 4])
  })

  it('关键词匹配标题、作者、英雄，不区分大小写', () => {
    expect(run(gs, { keyword: 'mouz' })).toEqual([1])
    expect(run(gs, { keyword: 'immortal' })).toEqual([1])
    expect(run(gs, { keyword: 'pudge' })).toEqual([2])
    expect(run(gs, { keyword: '  狮子 ' })).toEqual([3])
    expect(run(gs, { keyword: '莱恩' })).toEqual([1, 3])
  })

  it('英雄、语言多选', () => {
    expect(run(gs, { heroes: ['Lion'] })).toEqual([1, 3])
    expect(run(gs, { languages: ['russian', 'schinese'] })).toEqual([2, 3, 4])
    expect(run(gs, { heroes: ['Lion'], languages: ['russian'] })).toEqual([])
  })

  it('位置：包括未识别的原文和“没有位置”', () => {
    expect(run(gs, { roles: ['core'] })).toEqual([2])
    expect(run(gs, { roles: ['Лідер'] })).toEqual([4])
    expect(run(gs, { roles: [ROLE_NONE] })).toEqual([3])
  })

  it('版本：早于某个大版本时不包括没有版本号的', () => {
    expect(run(gs, { patch: { kind: 'upTo', major: '7.42' } })).toEqual([1, 2, 4])
    expect(run(gs, { patch: { kind: 'upTo', major: '7.41' } })).toEqual([2, 4])
    expect(run(gs, { patch: { kind: 'upTo', major: '7.40' } })).toEqual([2])
    expect(run(gs, { patch: { kind: 'unknown' } })).toEqual([3])
  })

  it('超过 N 天没更新', () => {
    expect(run(gs, { staleDays: 365 })).toEqual([2])
    expect(run(gs, { staleDays: 10 })).toEqual([1, 2, 3, 4])
    expect(run(gs, { staleDays: 11 })).toEqual([2])
  })

  it('白名单：只看 / 排除', () => {
    expect(run(gs, { whitelist: 'only' }, [2, 4])).toEqual([2, 4])
    expect(run(gs, { whitelist: 'exclude' }, [2, 4])).toEqual([1, 3])
  })
})

describe('facet / patchMajors', () => {
  const gs = [
    guide(1, { hero: 'Lion', patch: '7.42a' }),
    guide(2, { hero: 'Lion', patch: '7.9' }),
    guide(3, { hero: 'Abaddon', patch: '7.41f' }),
    guide(4, { hero: null, patch: '7.10' }),
  ]
  it('按数量排序，跳过 null', () => {
    expect(facet(gs, (g) => g.hero)).toEqual([
      { value: 'Lion', count: 2 },
      { value: 'Abaddon', count: 1 },
    ])
  })
  it('大版本从新到旧', () => {
    expect(patchMajors(gs).map((f) => f.value)).toEqual(['7.42', '7.41', '7.10', '7.9'])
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

describe('patchFreshness', () => {
  it('同大版本算新，落后 1 个一般，2 个以上过时', () => {
    expect(patchFreshness('7.42', '7.42')).toBe('fresh')
    expect(patchFreshness('7.41', '7.42')).toBe('mid')
    expect(patchFreshness('7.40', '7.42')).toBe('stale')
    expect(patchFreshness('6.88', '7.42')).toBe('stale')
  })
})

describe('activeFilters / clearFilter', () => {
  const names = { language: (v: string) => v.toUpperCase(), role: (v: string) => `R:${v}` }
  it('没有条件时为空', () => {
    expect(activeFilters(emptyFilters(), names)).toEqual([])
  })
  it('列出每个条件，去掉一个不影响其余', () => {
    const f: Filters = {
      ...emptyFilters(),
      keyword: ' lion ',
      patch: { kind: 'upTo', major: '7.40' },
      staleDays: 365,
      languages: ['en', 'ru'],
      whitelist: 'exclude',
    }
    expect(activeFilters(f, names).map((x) => `${x.label}:${x.value}`)).toEqual([
      '关键词:lion',
      '版本:7.40 及更早',
      '没更新:1 年以上',
      '语言:EN、RU',
      '白名单:排除',
    ])
    const g = clearFilter(f, 'languages')
    expect(g.languages).toEqual([])
    expect(g.patch).toEqual({ kind: 'upTo', major: '7.40' })
    expect(f.languages).toEqual(['en', 'ru'])
  })
})
