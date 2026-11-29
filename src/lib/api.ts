import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { CacheFile, Progress } from './types'

/**
 * 在浏览器里直接打开 Vite 开发服务器时（没有 Tauri 后端），
 * 用假数据代替，方便单独调界面。
 */
const useMock = !isTauri()

export async function loadCache(): Promise<CacheFile | null> {
  if (useMock) return (await import('./mock')).mockCache()
  return invoke<CacheFile | null>('load_cache')
}

export async function refreshList(onProgress: (p: Progress) => void): Promise<CacheFile> {
  if (useMock) return (await import('./mock')).mockRefresh(onProgress)
  const unlisten = await listen<Progress>('worker-progress', (e) => onProgress(e.payload))
  try {
    return await invoke<CacheFile>('refresh_list')
  } finally {
    unlisten()
  }
}
