<script lang="ts">
  import {
    compareMajor,
    emptyFilters,
    facet,
    isEmpty,
    patchMajor,
    patchMajors,
    ROLE_NONE,
    type Filters,
  } from './filters'
  import { languageLabel, roleLabel } from './format'
  import type { Guide } from './types'

  let {
    guides,
    filters = $bindable(),
    whitelistCount,
  }: { guides: Guide[]; filters: Filters; whitelistCount: number } = $props()

  let heroSearch = $state('')

  const heroes = $derived(facet(guides, (g) => g.hero))
  const visibleHeroes = $derived.by(() => {
    const q = heroSearch.trim().toLowerCase()
    const list = q ? heroes.filter((h) => h.value.toLowerCase().includes(q)) : heroes
    // 已勾选的排在最前，方便取消
    return [...list].sort((a, b) => Number(filters.heroes.includes(b.value)) - Number(filters.heroes.includes(a.value)))
  })
  const languages = $derived(facet(guides, (g) => g.language))
  const roles = $derived(facet(guides, (g) => g.role ?? ROLE_NONE))
  const majors = $derived(patchMajors(guides))
  const unknownPatch = $derived(guides.filter((g) => !g.patch).length)

  /** “早于 X”的选项：最老的那个版本没有意义，去掉 */
  const beforeOptions = $derived(
    majors.slice(0, -1).map((m) => ({
      major: m.value,
      count: guides.filter((g) => {
        const gm = patchMajor(g.patch)
        return gm !== null && compareMajor(gm, m.value) < 0
      }).length,
    })),
  )

  const STALE_OPTIONS = [30, 90, 180, 365, 730]

  function toggle(list: string[], value: string): string[] {
    return list.includes(value) ? list.filter((v) => v !== value) : [...list, value]
  }

  const patchValue = $derived(
    filters.patch.kind === 'before' ? `before:${filters.patch.major}` : filters.patch.kind,
  )
  function setPatch(v: string) {
    if (v.startsWith('before:')) filters.patch = { kind: 'before', major: v.slice(7) }
    else filters.patch = { kind: v === 'unknown' ? 'unknown' : 'any' }
  }

  function reset() {
    filters = emptyFilters()
    heroSearch = ''
  }
</script>

<aside>
  <div class="head">
    <h2>筛选</h2>
    {#if !isEmpty(filters)}
      <button type="button" class="link" onclick={reset}>重置</button>
    {/if}
  </div>

  <label class="field">
    <span class="label">关键词</span>
    <input type="search" placeholder="标题 / 作者 / 英雄" bind:value={filters.keyword} />
  </label>

  <section>
    <div class="label">版本</div>
    <select value={patchValue} onchange={(e) => setPatch(e.currentTarget.value)}>
      <option value="any">不限</option>
      {#each beforeOptions as o (o.major)}
        <option value="before:{o.major}">早于 {o.major}（{o.count}）</option>
      {/each}
      {#if unknownPatch > 0}
        <option value="unknown">标题里没有版本号（{unknownPatch}）</option>
      {/if}
    </select>
  </section>

  <section>
    <div class="label">更新时间</div>
    <select
      value={filters.staleDays ?? ''}
      onchange={(e) => (filters.staleDays = e.currentTarget.value ? Number(e.currentTarget.value) : null)}
    >
      <option value="">不限</option>
      {#each STALE_OPTIONS as d (d)}
        <option value={d}>超过 {d} 天没更新</option>
      {/each}
    </select>
  </section>

  <section>
    <div class="label">白名单（{whitelistCount}）</div>
    <div class="seg" role="radiogroup" aria-label="白名单">
      {#each [['all', '全部'], ['exclude', '排除'], ['only', '只看']] as [v, text] (v)}
        <button
          type="button"
          role="radio"
          aria-checked={filters.whitelist === v}
          class:on={filters.whitelist === v}
          onclick={() => (filters.whitelist = v as Filters['whitelist'])}>{text}</button
        >
      {/each}
    </div>
  </section>

  <section>
    <div class="label">语言</div>
    {#each languages as l (l.value)}
      <label class="check">
        <input
          type="checkbox"
          checked={filters.languages.includes(l.value)}
          onchange={() => (filters.languages = toggle(filters.languages, l.value))}
        />
        <span class="name">{languageLabel(l.value)}</span>
        <span class="count">{l.count}</span>
      </label>
    {/each}
  </section>

  <section>
    <div class="label">位置</div>
    {#each roles as r (r.value)}
      <label class="check">
        <input
          type="checkbox"
          checked={filters.roles.includes(r.value)}
          onchange={() => (filters.roles = toggle(filters.roles, r.value))}
        />
        <span class="name">{r.value === ROLE_NONE ? '标题里没有位置' : roleLabel(r.value)}</span>
        <span class="count">{r.count}</span>
      </label>
    {/each}
  </section>

  <section class="heroes">
    <div class="label">
      英雄{#if filters.heroes.length}（已选 {filters.heroes.length}）{/if}
    </div>
    <input type="search" placeholder="搜索英雄" bind:value={heroSearch} />
    <div class="hero-list">
      {#each visibleHeroes as h (h.value)}
        <label class="check">
          <input
            type="checkbox"
            checked={filters.heroes.includes(h.value)}
            onchange={() => (filters.heroes = toggle(filters.heroes, h.value))}
          />
          <span class="name">{h.value}</span>
          <span class="count">{h.count}</span>
        </label>
      {:else}
        <div class="none">没有匹配的英雄</div>
      {/each}
    </div>
  </section>
</aside>

<style>
  aside {
    width: 240px;
    flex-shrink: 0;
    overflow-y: auto;
    padding: 12px 14px 16px;
    border-right: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 14px;
  }
  .label {
    display: block;
    margin-bottom: 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }
  section, .field { display: block; }
  input[type='search'], select {
    width: 100%;
    padding: 5px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }
  input[type='search']:focus, select:focus {
    outline: 2px solid var(--accent);
    outline-offset: -1px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0;
    cursor: pointer;
  }
  .check input { margin: 0; accent-color: var(--accent); }
  .check .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .count {
    font-size: 12px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .heroes input[type='search'] { margin-bottom: 6px; }
  .hero-list {
    max-height: 260px;
    overflow-y: auto;
    padding-right: 4px;
  }
  .none { color: var(--text-muted); font-size: 12px; }
  .seg {
    display: flex;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }
  .seg button {
    flex: 1;
    padding: 4px 0;
    border: none;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }
  .seg button + button { border-left: 1px solid var(--border); }
  .seg button.on {
    background: var(--accent);
    color: var(--accent-text);
  }
</style>
