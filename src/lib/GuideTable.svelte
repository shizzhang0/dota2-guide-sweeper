<script lang="ts">
  import type { SvelteSet } from 'svelte/reactivity'
  import { patchFreshness, patchMajor, rangeIds, type Freshness } from './filters'
  import { heroName } from './heroes'
  import { formatAge, formatCount, formatDate, languageLabel, roleLabel } from './format'
  import type { Guide } from './types'

  let {
    guides,
    newestMajor,
    now,
    selected,
    whitelist,
    onToggleWhitelist,
    onOpen,
  }: {
    guides: Guide[]
    /** 全部订阅里最新的大版本，用来给版本号上色 */
    newestMajor: string | null
    /** 当前时间（Unix 秒），算“多久前更新” */
    now: number
    selected: SvelteSet<number>
    whitelist: ReadonlySet<number>
    onToggleWhitelist: (id: number) => void
    onOpen: (id: number) => void
  } = $props()

  type SortKey = 'patch' | 'title' | 'ownerName' | 'timeUpdated' | 'timeSubscribed' | 'upvotes'
  const columns: { key: SortKey; label: string; cls: string }[] = [
    { key: 'patch', label: '版本', cls: 'col-patch' },
    { key: 'title', label: '指南', cls: 'col-title' },
    { key: 'ownerName', label: '作者', cls: 'col-author' },
    { key: 'timeUpdated', label: '更新', cls: 'col-age' },
    { key: 'timeSubscribed', label: '订阅于', cls: 'col-date' },
    { key: 'upvotes', label: '点赞', cls: 'col-votes' },
  ]
  const DESC_FIRST: SortKey[] = ['patch', 'timeUpdated', 'timeSubscribed', 'upvotes']

  let sortKey = $state<SortKey>('timeSubscribed')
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

  const sorted = $derived.by(() => {
    const dir = sortDesc ? -1 : 1
    return [...guides].sort((a, b) => {
      const va = a[sortKey]
      const vb = b[sortKey]
      // 空值始终排在最后
      if (va == null || vb == null) return va == null ? (vb == null ? a.id - b.id : 1) : -1
      const c = typeof va === 'number' && typeof vb === 'number'
        ? va - vb
        : String(va).localeCompare(String(vb), 'zh-CN', { numeric: true })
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
    // 星标和打开链接的按钮自己处理
    if ((e.target as HTMLElement).closest('button')) return
    const on = !selected.has(id)
    const ids = e.shiftKey ? rangeIds(order, anchor, id) : [id]
    ids.forEach((x) => (on ? selected.add(x) : selected.delete(x)))
    anchor = id
  }

  function preventShiftTextSelect(e: MouseEvent) {
    if (e.shiftKey) e.preventDefault()
  }

  function freshness(patch: string | null): Freshness | 'none' {
    const m = patchMajor(patch)
    return m && newestMajor ? patchFreshness(m, newestMajor) : 'none'
  }

  /** 半年没更新偏旧，一年以上算过时 */
  function ageClass(unix: number): string {
    const days = (now - unix) / 86400
    return days >= 365 ? 'stale' : days >= 180 ? 'mid' : ''
  }

  const subline = (g: Guide) => [g.hero ? heroName(g.hero) : null, g.role ? roleLabel(g.role) : null].filter(Boolean).join(' · ')
</script>

<div class="table-wrap">
  <table>
    <colgroup>
      <col class="col-check" /><col class="col-star" />
      {#each columns as col (col.key)}<col class={col.cls} />{/each}
    </colgroup>
    <thead>
      <tr>
        <th>
          <input
            type="checkbox"
            aria-label="全选当前列表"
            checked={allChecked}
            indeterminate={someChecked}
            onchange={toggleAllVisible}
          />
        </th>
        <th><span class="sr-only">白名单</span></th>
        {#each columns as col (col.key)}
          <th aria-sort={sortKey === col.key ? (sortDesc ? 'descending' : 'ascending') : 'none'}>
            <button type="button" class="sort" class:on={sortKey === col.key} onclick={() => toggleSort(col.key)}>
              {col.label}
              {#if sortKey === col.key}
                <svg class="sort-mark" class:asc={!sortDesc} viewBox="0 0 10 10" aria-hidden="true"><path d="M2 3.5 5 6.5 8 3.5" /></svg>
              {/if}
            </button>
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as g (g.id)}
        {@const isSel = selected.has(g.id)}
        {@const listed = whitelist.has(g.id)}
        {@const sub = subline(g)}
        <tr class:sel={isSel} onclick={(e) => onRowClick(e, g.id)} onmousedown={preventShiftTextSelect}>
          <td class="check">
            <input type="checkbox" checked={isSel} aria-label="选择 {g.title}" />
          </td>
          <td class="star-cell">
            <button
              type="button"
              class="star"
              class:on={listed}
              title={listed ? '在白名单里，不会被取消订阅（点击移出）' : '加入白名单'}
              aria-pressed={listed}
              aria-label="白名单"
              onclick={() => onToggleWhitelist(g.id)}
            >
              <svg viewBox="0 0 16 16" aria-hidden="true"
                ><path d="M8 1.6 9.9 5.6 14.3 6.1 11 9.1 11.9 13.5 8 11.3 4.1 13.5 5 9.1 1.7 6.1 6.1 5.6Z" /></svg
              >
            </button>
          </td>
          <td>
            {#if g.patch}
              <span class="ptag {freshness(g.patch)} num">{g.patch}</span>
            {:else}
              <span class="ptag none">—</span>
            {/if}
          </td>
          <td>
            <div class="title-cell">
              <div class="stack">
                <span class="title" title={g.title}>{g.title}</span>
                <span class="sub" title={g.hero ?? undefined}>
                  {#if g.language}<span class="lang">{languageLabel(g.language)}</span>{/if}{sub}
                </span>
              </div>
              <button type="button" class="open" title="在浏览器里打开创意工坊页面" aria-label="在浏览器里打开" onclick={() => onOpen(g.id)}>
                <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3H3v10h10v-3M9 2h5v5M14 2 7.5 8.5" /></svg>
              </button>
            </div>
          </td>
          <td class="author" title={g.ownerName ?? g.owner}>{g.ownerName ?? '—'}</td>
          <td class="age {ageClass(g.timeUpdated)}" title={formatDate(g.timeUpdated)}>{formatAge(g.timeUpdated, now)}</td>
          <td class="date num">{formatDate(g.timeSubscribed)}</td>
          <td class="votes num" title="赞 {g.upvotes} / 踩 {g.downvotes}">{formatCount(g.upvotes)}</td>
        </tr>
      {:else}
        <tr class="empty-row"><td colspan="8">没有符合筛选条件的指南，试试去掉几个条件</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .table-wrap {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--surface);
  }
  table {
    width: 100%;
    min-width: 820px;
    border-collapse: separate;
    border-spacing: 0;
    table-layout: fixed;
  }
  .col-check { width: 40px; }
  .col-star { width: 30px; }
  .col-patch { width: 76px; }
  .col-title { width: auto; }
  .col-author { width: 140px; }
  .col-age { width: 112px; }
  .col-date { width: 100px; }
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
  button.sort {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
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
    height: 46px;
    padding: 0 10px;
    border-bottom: 1px solid var(--line-soft);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  td.check { padding-left: 13px; padding-right: 0; }
  td.star-cell { padding: 0; text-align: center; }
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
  .ptag.fresh { color: var(--fresh); background: color-mix(in srgb, var(--fresh) 15%, transparent); }
  .ptag.mid { color: var(--mid); background: color-mix(in srgb, var(--mid) 16%, transparent); }
  .ptag.stale { color: var(--stale); background: color-mix(in srgb, var(--stale) 16%, transparent); }
  .ptag.none { color: var(--faint); }

  .title-cell { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .stack { display: flex; flex-direction: column; min-width: 0; flex: 1; line-height: 1.3; }
  .title { overflow: hidden; text-overflow: ellipsis; font-weight: 500; }
  .sub { overflow: hidden; text-overflow: ellipsis; font-size: 12px; color: var(--muted); }
  .lang {
    display: inline-block;
    margin-right: 6px;
    padding: 0 4px;
    border: 1px solid var(--line);
    border-radius: 2px;
    font-size: 11px;
    line-height: 15px;
  }
  .author { color: var(--muted); }
  .age { color: var(--muted); }
  .age.mid { color: var(--mid); }
  .age.stale { color: var(--stale); }
  .date { color: var(--muted); }
  .votes { color: var(--ink); }

  button.star, button.open {
    display: inline-flex;
    padding: 4px;
    border: none;
    border-radius: 2px;
    background: none;
    color: var(--faint);
    cursor: pointer;
  }
  button.star svg, button.open svg { width: 15px; height: 15px; }
  button.star svg { fill: none; stroke: currentColor; stroke-width: 1.3; stroke-linejoin: round; }
  button.star.on { color: var(--star); }
  button.star.on svg { fill: currentColor; }
  button.open { flex-shrink: 0; opacity: 0; }
  button.open svg { fill: none; stroke: currentColor; stroke-width: 1.4; }
  tr:hover button.open, button.open:focus-visible { opacity: 1; }
  button.star:hover, button.open:hover { background: var(--raised); color: var(--ink); }
  button.star.on:hover { color: var(--star); }

  .empty-row td {
    height: auto;
    padding: 48px;
    text-align: center;
    color: var(--muted);
    cursor: default;
  }
  .empty-row:hover td { background: none; }
</style>
