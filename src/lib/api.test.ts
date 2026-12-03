import { describe, expect, it } from 'vitest'
import { errorCode, errorText, steamNotReady } from './api'

describe('后端错误', () => {
  it('带代码的错误：取文字和代码', () => {
    const e = { message: '连接 Steam 失败', code: 'steamUnavailable' }
    expect(errorText(e)).toBe('连接 Steam 失败')
    expect(errorCode(e)).toBe('steamUnavailable')
    expect(steamNotReady(e)).toBe(true)
    expect(steamNotReady({ message: '没登录', code: 'steamSignedOut' })).toBe(true)
  })

  it('没有代码的错误不算“Steam 还没就绪”，即使文字里有相同的字', () => {
    const e = { message: '连接 Steam 失败' }
    expect(errorText(e)).toBe('连接 Steam 失败')
    expect(errorCode(e)).toBeNull()
    expect(steamNotReady(e)).toBe(false)
    expect(steamNotReady('连接 Steam 失败')).toBe(false)
  })

  it('纯文字和 Error 也能取到文字', () => {
    expect(errorText('已有 Steam 操作在进行中')).toBe('已有 Steam 操作在进行中')
    expect(errorText(new Error('坏了'))).toBe('坏了')
    expect(errorText(null)).toBe('null')
  })
})
