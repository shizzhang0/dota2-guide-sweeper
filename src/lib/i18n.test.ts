import { describe, expect, it } from 'vitest'
import { setLang, t, tAround } from './i18n.svelte'

describe('英文单复数', () => {
  it('1 条用单数，其他用复数', () => {
    setLang('en')
    expect(t('dialog.confirm', { n: 1 })).toBe('Unsubscribe from 1 guide?')
    expect(t('dialog.confirm', { n: 3 })).toBe('Unsubscribe from 3 guides?')
    expect(t('dialog.unsubscribedPartial', { ok: 1, fail: 2 })).toBe('Unsubscribed from 1 guide, 2 failed')
    expect(tAround('bar.total', { n: 1 })).toEqual(['', ' guide'])
    expect(tAround('bar.total', { n: 0 })).toEqual(['', ' guides'])
  })
  it('中文不受影响', () => {
    setLang('zh')
    expect(t('dialog.confirm', { n: 1 })).toBe('取消订阅 1 条指南？')
    expect(tAround('bar.total', { n: 5 })).toEqual(['共 ', ' 条'])
  })
  it('参数里的文字原样放进去', () => {
    setLang('en')
    expect(t('open.failed', { e: '{n:a|b}' })).toBe('Couldn’t open the page: {n:a|b}')
  })
})
