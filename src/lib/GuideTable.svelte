<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { SvelteSet } from 'svelte/reactivity'
  import { rangeIds } from './filters'
  import { heroLabel } from './heroes'
  import { lang, t } from './i18n.svelte'
  import { formatAge, formatCount, formatDate, guideTitle, languageLabel, roleLabel } from './format'
  import type { Guide } from './types'

  let {
    guides,
    now,
    selected,
    onOpen,
    emptyText,
    headerFilter,
  }: {
    guides: Guide[]
    /** 当前时间（Unix 秒），算“多久前更新” */
    now: number
    selected: SvelteSet<number>
    onOpen: (id: number) => void
    /** 列表为空时显示的话 */
    emptyText: string
    /** 表头里的筛选入口（版本、英雄、位置、语言） */
    headerFilter?: Snippet<[SortKey]>
  } = $props()

  type SortKey = 'patch' | 'hero' | 'role' | 'language' | 'title' | 'ownerName' | 'timeUpdated' | 'upvotes'
  const columns: { key: SortKey; cls: string }[] = [
    { key: 'patch', cls: 'col-patch' },
    { key: 'hero', cls: 'col-hero' },
    { key: 'role', cls: 'col-role' },
    { key: 'language', cls: 'col-lang' },
    { key: 'title', cls: 'col-title' },
    { key: 'ownerName', cls: 'col-author' },
    { key: 'timeUpdated', cls: 'col-age' },
    { key: 'upvotes', cls: 'col-votes' },
  ]
  const DESC_FIRST: SortKey[] = ['patch', 'timeUpdated', 'upvotes']
  /** 表头带筛选（漏斗）的列 */
  const FILTERABLE: SortKey[] = ['patch', 'hero', 'role', 'language']

  // 默认按版本从新到旧：离分界最近、最可能还有用的排在前面，方便挑出来保留
  let sortKey = $state<SortKey>('patch')
  let sortDesc = $state(true)
  /** Shift 连选的起点 */
  let anchor = $state<number | null>(null)

  function toggleSort(key: SortKey) {
    if (sortKey === key) {
      sortDesc = !sortDesc
    } else {
      sortKey = key
      sortDesc = DESC_FIRST.includes(key)
    }
  }

  /** 排序用的值：英雄、位置、语言按显示出来的文字排，和看到的一致 */
  function sortValue(g: Guide, key: SortKey): string | number | null {
    switch (key) {
      case 'hero': return g.hero ? heroLabel(g.hero) : null
      case 'role': return g.role ? roleLabel(g.role) : null
      case 'language': return g.language ? languageLabel(g.language) : null
      default: return g[key]
    }
  }

  const sorted = $derived.by(() => {
    const dir = sortDesc ? -1 : 1
    return [...guides].sort((a, b) => {
      const va = sortValue(a, sortKey)
      const vb = sortValue(b, sortKey)
      // 空值始终排在最后
      if (va == null || vb == null) return va == null ? (vb == null ? a.id - b.id : 1) : -1
      const c = typeof va === 'number' && typeof vb === 'number'
        ? va - vb
        : String(va).localeCompare(String(vb), lang() === 'en' ? 'en' : 'zh-CN', { numeric: true })
      return c * dir || a.id - b.id
    })
  })
  const order = $derived(sorted.map((g) => g.id))

  const selectedVisible = $derived(order.filter((id) => selected.has(id)).length)
  const allChecked = $derived(order.length > 0 && selectedVisible === order.length)
  const someChecked = $derived(selectedVisible > 0 && !allChecked)

  function toggleAllVisible() {
    if (allChecked) order.forEach((id) => selected.delete(id))
    else order.forEach((id) => selected.add(id))
  }

  function onRowClick(e: MouseEvent, id: number) {
    // 打开链接的按钮自己处理
    if ((e.target as HTMLElement).closest('button')) return
    const on = !selected.has(id)
    const ids = e.shiftKey ? rangeIds(order, anchor, id) : [id]
    ids.forEach((x) => (on ? selected.add(x) : selected.delete(x)))
    anchor = id
  }

  function preventShiftTextSelect(e: MouseEvent) {
    if (e.shiftKey) e.preventDefault()
  }

  /** 半年没更新偏旧，一年以上算过时 */
  function ageClass(unix: number): string {
    if (!unix) return '' // 没有更新时间（查不到详情的指南）：显示“—”，保持灰色
    const days = (now - unix) / 86400
    return days >= 365 ? 'stale' : days >= 180 ? 'mid' : ''
  }
</script>

<div class="table-wrap">
  <table>
    <colgroup>
      <col class="col-check" />
      {#each columns as col (col.key)}<col class={col.cls} />{/each}
    </colgroup>
    <thead>
      <tr>
        <th>
          <input
            type="checkbox"
            aria-label={t('table.selectAll')}
            checked={allChecked}
            indeterminate={someChecked}
            onchange={toggleAllVisible}
          />
        </th>
        {#each columns as col (col.key)}
          <th aria-sort={sortKey === col.key ? (sortDesc ? 'descending' : 'ascending') : 'none'}>
            <div class="th">
              <button type="button" class="sort" class:on={sortKey === col.key} onclick={() => toggleSort(col.key)}>
                {t(`col.${col.key}`)}
                {#if sortKey === col.key}
                  <svg class="sort-mark" class:asc={!sortDesc} viewBox="0 0 10 10" aria-hidden="true"><path d="M2 3.5 5 6.5 8 3.5" /></svg>
                {/if}
              </button>
              {#if headerFilter && FILTERABLE.includes(col.key)}{@render headerFilter(col.key)}{/if}
            </div>
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as g (g.id)}
        {@const isSel = selected.has(g.id)}
        <tr class:sel={isSel} onclick={(e) => onRowClick(e, g.id)} onmousedown={preventShiftTextSelect}>
          <td class="check">
            <input type="checkbox" checked={isSel} aria-label={t('table.select', { t: guideTitle(g) })} />
          </td>
          <td>
            {#if g.patch}
              <span class="ptag num">{g.patch}</span>
            {:else}
              <span class="dash" aria-label="—"></span>
            {/if}
          </td>
          <td class="hero" title={g.hero ?? undefined}>{#if g.hero}{heroLabel(g.hero)}{:else}<span class="dash" aria-label="—"></span>{/if}</td>
          <td class="role">{#if g.role}{roleLabel(g.role)}{:else}<span class="dash" aria-label="—"></span>{/if}</td>
          <td>{#if g.language}<span class="lang">{languageLabel(g.language)}</span>{:else}<span class="dash" aria-label="—"></span>{/if}</td>
          <td>
            <div class="title-cell">
              {#if g.title}
                <span class="title" title={g.title}>{g.title}</span>
              {:else}
                <span class="title unavailable" title={t('table.unavailableTitle')}>{guideTitle(g)}</span>
              {/if}
              <button type="button" class="open" title={t('table.openTitle')} aria-label={t('table.openLabel')} onclick={() => onOpen(g.id)}>
                <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3H3v10h10v-3M9 2h5v5M14 2 7.5 8.5" /></svg>
              </button>
            </div>
          </td>
          <td class="author" title={g.ownerName ?? g.owner}>{#if g.ownerName}{g.ownerName}{:else}<span class="dash" aria-label="—"></span>{/if}</td>
          <td class="age {ageClass(g.timeUpdated)}" title={formatDate(g.timeUpdated)}>{formatAge(g.timeUpdated, now)}</td>
          <td class="votes num" title={t('table.votes', { u: g.upvotes, d: g.downvotes })}>{formatCount(g.upvotes)}</td>
        </tr>
      {:else}
        <tr class="empty-row"><td colspan="9">{emptyText}</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .table-wrap {
    flex: 1;
    min-height: 0;
    overflow: auto;
    /* 一直给滚动条留位置：条数变多出现滚动条时，表格不会突然变窄 */
    scrollbar-gutter: stable;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
  }
  table {
    width: 100%;
    /* 窗口最小宽 1000px 时表格可用约 940px（减去边距、边框、滚动条），不能超过它，否则出现横向滚动条 */
    min-width: 900px;
    border-collapse: separate;
    border-spacing: 0;
    table-layout: fixed;
  }
  .col-check { width: 40px; }
  .col-patch { width: 96px; }
  .col-hero { width: 136px; }
  .col-role { width: 86px; }
  .col-lang { width: 82px; }
  .col-title { width: auto; }
  .col-author { width: 140px; }
  .col-age { width: 112px; }
  .col-votes { width: 70px; }

  thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 36px;
    padding: 0;
    background: var(--surface);
    border-bottom: 1px solid var(--line);
    text-align: left;
  }
  thead th:first-child { padding-left: 13px; }
  .th { display: flex; align-items: center; height: 100%; }
  /* 带筛选的列：排序按钮只占文字宽度，漏斗紧跟在后面，看得出是这一列的 */
  .th:has(:global(.vfilter, .cfilter)) button.sort { flex: 0 0 auto; padding-right: 2px; }
  button.sort {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 10px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
    cursor: pointer;
    user-select: none;
  }
  button.sort:hover, button.sort.on { color: var(--ink); }
  button.sort:focus-visible { outline: 2px solid var(--gold); outline-offset: -2px; }
  .sort-mark { width: 10px; height: 10px; fill: none; stroke: var(--gold); stroke-width: 1.6; }
  .sort-mark.asc { transform: rotate(180deg); }

  td {
    height: 38px;
    padding: 0 10px;
    border-bottom: 1px solid var(--line-soft);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  td.check { padding-left: 13px; padding-right: 0; }
  tbody tr { cursor: pointer; }
  tbody tr:hover td { background: var(--hover); }
  tbody tr.sel td { background: var(--sel-bg); }
  tbody tr.sel:hover td { background: var(--sel-hover); }
  tbody tr.sel td:first-child { box-shadow: inset 3px 0 0 var(--gold); }

  /* 版本号：按新旧上色 */
  .ptag {
    display: inline-block;
    min-width: 48px;
    padding: 1px 6px;
    border-radius: 2px;
    text-align: center;
    font-size: 13px;
    font-weight: 600;
  }
  .ptag:not(.none) { color: var(--stale); background: color-mix(in srgb, var(--stale) 16%, transparent); }

  .title-cell { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .title { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; font-weight: 500; }
  .title.unavailable { color: var(--muted); font-weight: 400; font-style: italic; }
  .hero { color: var(--ink); }
  .role { color: var(--muted); }
  .lang {
    display: inline-block;
    padding: 0 4px;
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 2px;
    font-size: 11px;
    line-height: 15px;
  }
  .author { color: var(--muted); }
  .age { color: var(--muted); }
  .age.mid { color: var(--mid); }
  .age.stale { color: var(--stale); }
  .votes { color: var(--ink); }

  button.open {
    display: inline-flex;
    padding: 4px;
    border: none;
    border-radius: 2px;
    background: none;
    color: var(--faint);
    cursor: pointer;
  }
  button.open svg { width: 15px; height: 15px; }
  button.open { flex-shrink: 0; opacity: 0; }
  button.open svg { fill: none; stroke: currentColor; stroke-width: 1.4; }
  tr:hover button.open, button.open:focus-visible { opacity: 1; }
  button.open:hover { background: var(--raised); color: var(--ink); }

  .empty-row td {
    height: auto;
    padding: 48px;
    text-align: center;
    color: var(--muted);
    cursor: default;
  }
  .empty-row:hover td { background: none; }
</style>
