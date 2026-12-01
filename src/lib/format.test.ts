import { describe, expect, it } from 'vitest'
import { formatAge } from './format'
import { setLang } from './i18n.svelte'

const NOW = 1_800_000_000
const DAY = 86400

describe('formatAge', () => {
  it('从天到年', () => {
    setLang('zh')
    expect(formatAge(NOW - 3600, NOW)).toBe('今天')
    expect(formatAge(NOW - 12 * DAY, NOW)).toBe('12 天前')
    expect(formatAge(NOW - 40 * DAY, NOW)).toBe('1 个月前')
    expect(formatAge(NOW - 365 * DAY, NOW)).toBe('1 年前')
    expect(formatAge(NOW - 487 * DAY, NOW)).toBe('1 年 4 个月前')
    expect(formatAge(0, NOW)).toBe('—')
  })
  it('英文：单复数', () => {
    setLang('en')
    expect(formatAge(NOW - 3600, NOW)).toBe('today')
    expect(formatAge(NOW - 1 * DAY, NOW)).toBe('1 day ago')
    expect(formatAge(NOW - 12 * DAY, NOW)).toBe('12 days ago')
    expect(formatAge(NOW - 40 * DAY, NOW)).toBe('1 month ago')
    expect(formatAge(NOW - 365 * DAY, NOW)).toBe('1 year ago')
    expect(formatAge(NOW - 487 * DAY, NOW)).toBe('1 yr 4 mo ago')
  })
})
