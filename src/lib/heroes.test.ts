import { describe, expect, it } from 'vitest'
import { heroName } from './heroes'

describe('heroName', () => {
  it('英文名 → 官方中文名', () => {
    expect(heroName('Anti-Mage')).toBe('敌法师')
    expect(heroName("Nature's Prophet")).toBe('自然先知')
    expect(heroName('Largo')).toBe('朗戈')
    expect(heroName('Bex & Bogg')).toBe('贝格至友')
  })
  it('忽略大小写和空格，认得旧名', () => {
    expect(heroName('TINKER')).toBe('修补匠')
    expect(heroName('Ring Master')).toBe('百戏大王')
    expect(heroName('Outworld Devourer')).toBe('殁境神蚀者')
  })
  it('认不出的原样返回', () => {
    expect(heroName('Some New Hero')).toBe('Some New Hero')
  })
})
