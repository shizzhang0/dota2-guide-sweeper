import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { guideUrl } from './format'
import type { CacheFile, Progress } from './types'

/**
 * 在浏览器里直接打开 Vite 开发服务器时（没有 Tauri 后端），
 * 用假数据代替，方便单独调界面。
 */
const useMock = !isTauri()
const mock = () => import('./mock')

export async function loadCache(): Promise<CacheFile | null> {
  if (useMock) return (await mock()).mockCache()
  return invoke<CacheFile | null>('load_cache')
}

export async function refreshList(onProgress: (p: Progress) => void): Promise<CacheFile> {
  if (useMock) return (await mock()).mockRefresh(onProgress)
  const unlisten = await listen<Progress>('worker-progress', (e) => onProgress(e.payload))
  try {
    return await invoke<CacheFile>('refresh_list')
  } finally {
    unlisten()
  }
}

export async function loadWhitelist(): Promise<number[]> {
  if (useMock) return (await mock()).mockLoadWhitelist()
  return invoke<number[]>('load_whitelist')
}

export async function saveWhitelist(ids: number[]): Promise<void> {
  if (useMock) return (await mock()).mockSaveWhitelist(ids)
  return invoke('save_whitelist', { ids })
}

/** 用系统默认浏览器打开指南的创意工坊页面 */
export async function openGuide(id: number): Promise<void> {
  if (useMock) {
    window.open(guideUrl(id), '_blank')
    return
  }
  const { openUrl } = await import('@tauri-apps/plugin-opener')
  await openUrl(guideUrl(id))
}
