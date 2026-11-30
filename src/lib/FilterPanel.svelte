<script lang="ts">
  import {
    compareMajor,
    facet,
    patchFreshness,
    patchMajors,
    ROLE_NONE,
    STALE_OPTIONS,
    type Filters,
  } from './filters'
  import { languageName, roleLabel } from './format'
  import { heroName } from './heroes'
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
    // 中文名、英文名都能搜
    const list = q
      ? heroes.filter((h) => h.value.toLowerCase().includes(q) || heroName(h.value).toLowerCase().includes(q))
      : heroes
    // 已选的排在最前，方便取消
    return [...list].sort((a, b) => Number(filters.heroes.includes(b.value)) - Number(filters.heroes.includes(a.value)))
  })
  const languages = $derived(facet(guides, (g) => g.language))
  const roles = $derived(facet(guides, (g) => g.role ?? ROLE_NONE))

  // 版本分布：每个大版本一行，从新到旧；最后一行是标题里没有版本号的
  const majors = $derived(patchMajors(guides))
  const newest = $derived(majors[0]?.value ?? null)
  const unknownPatch = $derived(guides.filter((g) => !g.patch).length)
  const upTo = $derived(filters.patch.kind === 'upTo' ? filters.patch.major : null)
  /** 选中的版本及更早一共多少条 */
  const upToCount = $derived(
    upTo ? majors.filter((m) => compareMajor(m.value, upTo) <= 0).reduce((n, m) => n + m.count, 0) : 0,
  )

  /** 版本太多时只单独列最新的几个，更早的并成一行（可以展开） */
  const SHOWN_MAJORS = 8
  let expanded = $state(false)
  const folded = $derived(
    !expanded &&
      majors.length > SHOWN_MAJORS + 1 &&
      // 选中的是被并起来的某个更老的版本时，不折叠，免得看不到选了哪个
      !(upTo !== null && compareMajor(upTo, majors[SHOWN_MAJORS].value) < 0),
  )
  const shownMajors = $derived(folded ? majors.slice(0, SHOWN_MAJORS) : majors)
  const older = $derived(folded ? majors.slice(SHOWN_MAJORS) : [])
  const olderCount = $derived(older.reduce((n, m) => n + m.count, 0))
  /** 并起来的那行代表“其中最新的一个及更早” */
  const olderTop = $derived(older[0]?.value ?? null)
  const olderMax = $derived(older.length ? older[0].value : '')
  const olderMin = $derived(older.length ? older[older.length - 1].value : '')
  const barMax = $derived(Math.max(1, unknownPatch, olderCount, ...majors.map((m) => m.count)))

  function pickMajor(major: string) {
    filters.patch = upTo === major ? { kind: 'any' } : { kind: 'upTo', major }
  }
  function pickUnknown() {
    filters.patch = filters.patch.kind === 'unknown' ? { kind: 'any' } : { kind: 'unknown' }
  }

  function toggle(list: string[], value: string): string[] {
    return list.includes(value) ? list.filter((v) => v !== value) : [...list, value]
  }

  const WHITELIST_OPTIONS: [Filters['whitelist'], string][] = [
    ['all', '全部'],
    ['exclude', '排除'],
    ['only', '只看'],
  ]
</script>

<aside>
  <input type="search" placeholder="搜索标题、作者、英雄" aria-label="关键词" bind:value={filters.keyword} />

  <section>
    <h3>版本 <span class="hint">点一个版本，筛出它和更早的</span></h3>
    <div class="patches" class:picking={filters.patch.kind !== 'any'}>
      {#each shownMajors as m (m.value)}
        {@const inRange = upTo !== null && compareMajor(m.value, upTo) <= 0}
        {#if upTo === m.value}
          <div class="cut" aria-hidden="true"><span>{m.value} 及更早 · {upToCount} 条</span></div>
        {/if}
        <button
          type="button"
          class="prow {newest ? patchFreshness(m.value, newest) : ''}"
          class:in={inRange}
          aria-pressed={upTo === m.value}
          title="筛出 {m.value} 及更早的指南"
          onclick={() => pickMajor(m.value)}
        >
          <span class="v">{m.value}</span>
          <span class="track"><span class="bar" style:width="{(m.count / barMax) * 100}%"></span></span>
          <span class="c num">{m.count}</span>
        </button>
      {/each}
      {#if olderTop}
        {@const inRange = upTo !== null && compareMajor(olderTop, upTo) <= 0}
        {#if upTo === olderTop}
          <div class="cut" aria-hidden="true"><span>{olderTop} 及更早 · {upToCount} 条</span></div>
        {/if}
        <button
          type="button"
          class="prow {newest ? patchFreshness(olderTop, newest) : ''}"
          class:in={inRange}
          aria-pressed={upTo === olderTop}
          title="筛出 {olderTop} 及更早的指南（{olderMin} – {olderMax}，共 {older.length} 个版本）"
          onclick={() => pickMajor(olderTop)}
        >
          <span class="v">≤{olderTop}</span>
          <span class="track"><span class="bar" style:width="{(olderCount / barMax) * 100}%"></span></span>
          <span class="c num">{olderCount}</span>
        </button>
      {/if}
      {#if unknownPatch > 0}
        <button
          type="button"
          class="prow none"
          class:in={filters.patch.kind === 'unknown'}
          aria-pressed={filters.patch.kind === 'unknown'}
          title="筛出标题里没有版本号的指南"
          onclick={pickUnknown}
        >
          <span class="v">无版本</span>
          <span class="track"><span class="bar" style:width="{(unknownPatch / barMax) * 100}%"></span></span>
          <span class="c num">{unknownPatch}</span>
        </button>
      {/if}
    </div>
    {#if majors.length > SHOWN_MAJORS + 1}
      <button type="button" class="link more" onclick={() => (expanded = !expanded)}>
        {expanded ? '收起旧版本' : `展开 ${older.length} 个旧版本`}
      </button>
    {/if}
  </section>

  <section>
    <h3>多久没更新</h3>
    <div class="chips">
      {#each STALE_OPTIONS as o (o.days)}
        <button
          type="button"
          class="chip"
          aria-pressed={filters.staleDays === o.days}
          onclick={() => (filters.staleDays = filters.staleDays === o.days ? null : o.days)}>{o.label}以上</button
        >
      {/each}
    </div>
  </section>

  <section>
    <h3>语言</h3>
    <div class="chips">
      {#each languages as l (l.value)}
        <button
          type="button"
          class="chip"
          aria-pressed={filters.languages.includes(l.value)}
          onclick={() => (filters.languages = toggle(filters.languages, l.value))}
          >{languageName(l.value)}<span class="n">{l.count}</span></button
        >
      {/each}
    </div>
  </section>

  <section>
    <h3>位置</h3>
    <div class="chips">
      {#each roles as r (r.value)}
        <button
          type="button"
          class="chip"
          aria-pressed={filters.roles.includes(r.value)}
          onclick={() => (filters.roles = toggle(filters.roles, r.value))}
          >{r.value === ROLE_NONE ? '未标注' : roleLabel(r.value)}<span class="n">{r.count}</span></button
        >
      {/each}
    </div>
  </section>

  <section>
    <h3>白名单 <span class="hint">{whitelistCount} 条</span></h3>
    <div class="chips" role="radiogroup" aria-label="白名单">
      {#each WHITELIST_OPTIONS as [v, text] (v)}
        <button
          type="button"
          class="chip"
          role="radio"
          aria-checked={filters.whitelist === v}
          onclick={() => (filters.whitelist = v)}>{text}</button
        >
      {/each}
    </div>
  </section>

  <section class="heroes">
    <h3>英雄{#if filters.heroes.length}<span class="hint">已选 {filters.heroes.length}</span>{/if}</h3>
    <input type="search" placeholder="搜索英雄（中英文都行）" aria-label="搜索英雄" bind:value={heroSearch} />
    <div class="chips hero-list">
      {#each visibleHeroes as h (h.value)}
        <button
          type="button"
          class="chip"
          aria-pressed={filters.heroes.includes(h.value)}
          title={h.value}
          onclick={() => (filters.heroes = toggle(filters.heroes, h.value))}
          >{heroName(h.value)}<span class="n">{h.count}</span></button
        >
      {:else}
        <div class="none">没有匹配的英雄</div>
      {/each}
    </div>
  </section>
</aside>

<style>
  aside {
    width: 272px;
    flex-shrink: 0;
    overflow-y: auto;
    padding: 16px 18px 20px;
    border-right: 1px solid var(--line);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  section { display: block; }
  h3 {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 8px;
    margin: 0 0 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
  }
  .hint { font-weight: 400; font-size: 12px; color: var(--faint); }

  /* 版本分布 */
  .patches { display: flex; flex-direction: column; gap: 1px; }
  .prow {
    all: unset;
    box-sizing: border-box;
    display: grid;
    grid-template-columns: 44px 1fr 32px;
    align-items: center;
    gap: 8px;
    height: 20px;
    padding: 0 4px;
    margin: 0 -4px;
    border-radius: 2px;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .prow:hover { background: var(--hover); }
  .prow:focus-visible { outline: 2px solid var(--gold); outline-offset: 0; }
  .track { height: 10px; }
  .bar { display: block; height: 100%; min-width: 2px; border-radius: 1px; background: var(--faint); }
  .c { text-align: right; font-weight: 400; color: var(--muted); }
  .prow.fresh .bar { background: var(--fresh); }
  .prow.mid .bar { background: var(--mid); }
  .prow.stale .bar { background: var(--stale); }
  .prow.stale .v { color: var(--stale); }
  .prow.none .v { font-weight: 400; color: var(--faint); }
  .prow.none .bar { background: var(--line); }
  /* 选了版本后，范围外的变暗 */
  .patches.picking .prow:not(.in) { opacity: 0.35; }
  .patches.picking .prow:not(.in):hover { opacity: 0.7; }
  .cut {
    position: relative;
    margin: 6px 0 4px;
    border-top: 1.5px dashed var(--gold);
  }
  .cut span {
    position: absolute;
    right: 0;
    top: -9px;
    padding-left: 6px;
    background: var(--surface);
    font-size: 11.5px;
    line-height: 16px;
    color: var(--gold);
  }

  .more { margin-top: 6px; font-size: 12px; }

  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .heroes input { margin-bottom: 8px; }
  .hero-list {
    max-height: 220px;
    overflow-y: auto;
    align-content: flex-start;
  }
  .none { color: var(--faint); font-size: 12px; }
</style>
