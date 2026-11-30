// 浏览器预览用的假数据，不会打包进 Tauri 运行路径（api.ts 里按需动态加载）
import type { CacheFile, Guide, Progress } from './types'

const HEROES = ['Lion', 'Pudge', 'Ogre Magi', 'Bloodseeker', 'Dark Willow', 'Earthshaker', 'Silencer', 'Windranger', 'Zeus', 'Medusa', 'Anti-Mage']
const LANGS = ['english', 'russian', 'schinese', 'english', 'russian', 'ukrainian']
const PATCHES = ['7.42a', '7.42a', '7.41f', '7.41c', '7.37e', '7.32c', '7.26c', null]
const ROLES = ['core', 'support', 'offlane', 'core', 'roamer', 'Лідер', null]
const AUTHORS = ['ImmortalFaith', 'HANEY', 'Ueio', 'GreyShark', null]

function fakeGuides(n: number): Guide[] {
  const now = Math.floor(Date.now() / 1000)
  return Array.from({ length: n }, (_, i) => {
    const hero = HEROES[i % HEROES.length]
    const patch = PATCHES[i % PATCHES.length]
    const role = ROLES[i % ROLES.length]
    const prefix = patch && role ? `${patch} (${role}) ` : ''
    return {
      id: 1_000_000_000 + i * 7919,
      title: `${prefix}示例指南 ${hero} #${i + 1}`,
      owner: String(76561198000000000n + BigInt(i % 23)),
      ownerName: AUTHORS[i % AUTHORS.length],
      tags: ['hero build', hero, LANGS[i % LANGS.length]],
      hero,
      language: LANGS[i % LANGS.length],
      patch,
      role: patch ? role : null,
      timeCreated: now - (i + 30) * 86400 * 9,
      timeUpdated: now - (i % 40) * 86400 * 11,
      timeSubscribed: now - i * 86400 * 3,
      upvotes: (i * 3797) % 42000,
      downvotes: (i * 13) % 1200,
    }
  })
}

export function mockCache(): CacheFile | null {
  return { fetchedAt: Math.floor(Date.now() / 1000) - 3600, guides: fakeGuides(120) }
}

export async function mockRefresh(onProgress: (p: Progress) => void): Promise<CacheFile> {
  const total = 120
  for (let done = 0; done < total; done += 50) {
    onProgress({ stage: 'details', done, total })
    await new Promise((r) => setTimeout(r, 300))
  }
  onProgress({ stage: 'names', done: 0, total: 23 })
  await new Promise((r) => setTimeout(r, 400))
  return { fetchedAt: Math.floor(Date.now() / 1000), guides: fakeGuides(total) }
}

let whitelist: number[] = [1_000_000_000 + 2 * 7919]

export async function mockLoadWhitelist(): Promise<number[]> {
  return [...whitelist]
}

export async function mockSaveWhitelist(ids: number[]): Promise<void> {
  whitelist = [...ids]
}
