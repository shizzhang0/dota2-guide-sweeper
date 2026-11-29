// 浏览器预览用的假数据，不会打包进 Tauri 运行路径（api.ts 里按需动态加载）
import type { CacheFile, Guide, Progress } from './types'

const HEROES = ['Lion', 'Pudge', 'Ogre Magi', 'Bloodseeker', 'Dark Willow', 'Earthshaker', 'Silencer', 'Windranger', 'Zeus', 'Medusa']
const LANGS = ['english', 'russian', 'schinese', 'ukrainian']
const PATCHES = ['7.26c', '7.30e', '7.32c', '7.37e', '7.39d', '7.41f', '7.42a']
const ROLES = ['Core', 'Support', 'Offlane']

function fakeGuides(n: number): Guide[] {
  const now = Math.floor(Date.now() / 1000)
  return Array.from({ length: n }, (_, i) => {
    const hero = HEROES[i % HEROES.length]
    return {
      id: 1_000_000_000 + i * 7919,
      title: `${PATCHES[i % PATCHES.length]} (${ROLES[i % ROLES.length]}) 示例指南 ${hero} #${i + 1}`,
      owner: String(76561198000000000n + BigInt(i % 23)),
      tags: ['hero build', hero, LANGS[i % LANGS.length]],
      hero,
      language: LANGS[i % LANGS.length],
      timeCreated: now - (i + 30) * 86400 * 9,
      timeUpdated: now - (i % 40) * 86400 * 11,
      timeSubscribed: now - i * 86400 * 3,
      upvotes: (i * 37) % 900,
      downvotes: (i * 13) % 120,
    }
  })
}

export function mockCache(): CacheFile | null {
  return { fetchedAt: Math.floor(Date.now() / 1000) - 3600, guides: fakeGuides(80) }
}

export async function mockRefresh(onProgress: (p: Progress) => void): Promise<CacheFile> {
  const total = 120
  for (let done = 0; done <= total; done += 50) {
    onProgress({ done: Math.min(done, total), total })
    await new Promise((r) => setTimeout(r, 300))
  }
  onProgress({ done: total, total })
  return { fetchedAt: Math.floor(Date.now() / 1000), guides: fakeGuides(total) }
}
