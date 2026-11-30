<script lang="ts">
  import type { SvelteSet } from 'svelte/reactivity'
  import { rangeIds } from './filters'
  import { formatCount, formatDate, languageLabel, roleLabel } from './format'
  import type { Guide } from './types'

  let {
    guides,
    selected,
    whitelist,
    onToggleWhitelist,
    onOpen,
  }: {
    guides: Guide[]
    selected: SvelteSet<number>
    whitelist: ReadonlySet<number>
    onToggleWhitelist: (id: number) => void
    onOpen: (id: number) => void
  } = $props()

  type SortKey =
    | 'hero' | 'language' | 'patch' | 'role' | 'title' | 'ownerName'
    | 'timeUpdated' | 'timeSubscribed' | 'upvotes'
  const columns: { key: SortKey; label: string; cls: string }[] = [
    { key: 'hero', label: '英雄', cls: 'col-hero' },
    { key: 'language', label: '语言', cls: 'col-lang' },
    { key: 'patch', label: '版本', cls: 'col-patch' },
    { key: 'role', label: '位置', cls: 'col-role' },
    { key: 'title', label: '标题', cls: 'col-title' },
    { key: 'ownerName', label: '作者', cls: 'col-author' },
    { key: 'timeUpdated', label: '更新时间', cls: 'col-date' },
    { key: 'timeSubscribed', label: '订阅时间', cls: 'col-date' },
    { key: 'upvotes', label: '赞 / 踩', cls: 'col-votes' },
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
</script>

<div class="table-wrap">
  <table>
    <thead>
      <tr>
        <th class="col-check">
          <input
            type="checkbox"
            aria-label="全选当前列表"
            checked={allChecked}
            indeterminate={someChecked}
            onchange={toggleAllVisible}
          />
        </th>
        <th class="col-star"><span class="sr-only">白名单</span></th>
        {#each columns as col (col.key)}
          <th class={col.cls} aria-sort={sortKey === col.key ? (sortDesc ? 'descending' : 'ascending') : 'none'}>
            <button type="button" class="sort" onclick={() => toggleSort(col.key)}>
              {col.label}
              <span class="sort-mark">{sortKey === col.key ? (sortDesc ? '▼' : '▲') : ''}</span>
            </button>
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as g (g.id)}
        {@const isSel = selected.has(g.id)}
        {@const listed = whitelist.has(g.id)}
        <tr class:sel={isSel} onclick={(e) => onRowClick(e, g.id)} onmousedown={preventShiftTextSelect}>
          <td class="col-check">
            <input type="checkbox" checked={isSel} aria-label="选择 {g.title}" />
          </td>
          <td class="col-star">
            <button
              type="button"
              class="star"
              class:on={listed}
              title={listed ? '在白名单里（点击移出）' : '加入白名单'}
              aria-pressed={listed}
              aria-label="白名单"
              onclick={() => onToggleWhitelist(g.id)}>{listed ? '★' : '☆'}</button
            >
          </td>
          <td class="col-hero">{g.hero ?? '—'}</td>
          <td class="col-lang"><span class="chip">{languageLabel(g.language)}</span></td>
          <td class="col-patch num">{g.patch ?? '—'}</td>
          <td class="col-role">{roleLabel(g.role)}</td>
          <td class="col-title">
            <div class="title-cell">
              <span class="title" title={g.title}>{g.title}</span>
              <button type="button" class="open" title="在浏览器里打开" aria-label="在浏览器里打开" onclick={() => onOpen(g.id)}
                >↗</button
              >
            </div>
          </td>
          <td class="col-author" title={g.ownerName ?? g.owner}>{g.ownerName ?? '—'}</td>
          <td class="col-date num">{formatDate(g.timeUpdated)}</td>
          <td class="col-date num">{formatDate(g.timeSubscribed)}</td>
          <td class="col-votes num" title="{g.upvotes} / {g.downvotes}">
            <span class="up">{formatCount(g.upvotes)}</span> / <span class="down">{formatCount(g.downvotes)}</span>
          </td>
        </tr>
      {:else}
        <tr class="empty-row"><td colspan="11">没有符合筛选条件的指南</td></tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .table-wrap {
    flex: 1;
    overflow: auto;
    min-height: 0;
    background: var(--surface);
  }
  table {
    width: 100%;
    min-width: 960px;
    border-collapse: collapse;
    table-layout: fixed;
  }
  thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    text-align: left;
    padding: 0;
  }
  button.sort {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    padding: 8px 8px;
    font-weight: 600;
    color: var(--text-muted);
    cursor: pointer;
    user-select: none;
  }
  button.sort:hover { color: var(--text); }
  button.sort:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .sort-mark { font-size: 10px; color: var(--accent); }
  td {
    padding: 6px 8px;
    border-bottom: 1px solid var(--border-subtle);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  tbody tr { cursor: pointer; }
  tbody tr:hover { background: var(--row-hover); }
  tbody tr.sel { background: var(--row-selected); }
  tbody tr.sel:hover { background: var(--row-selected-hover); }
  input[type='checkbox'] { margin: 0; accent-color: var(--accent); cursor: pointer; }
  .num { font-variant-numeric: tabular-nums; }
  .col-check { width: 34px; text-align: center; padding-left: 10px; padding-right: 0; }
  thead .col-check { padding: 0 0 0 10px; }
  .col-star { width: 30px; padding: 0; text-align: center; }
  .col-hero { width: 128px; }
  .col-lang { width: 58px; }
  .col-patch { width: 62px; }
  .col-role { width: 56px; }
  .col-title { width: auto; }
  .col-author { width: 120px; }
  .col-date { width: 96px; }
  .col-votes { width: 92px; }
  .title-cell { display: flex; align-items: center; gap: 4px; min-width: 0; }
  .title { overflow: hidden; text-overflow: ellipsis; }
  .chip {
    display: inline-block;
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--chip);
    font-size: 12px;
  }
  .up { color: var(--positive); }
  .down { color: var(--text-muted); }
  button.star, button.open {
    border: none;
    background: none;
    padding: 2px 4px;
    border-radius: 4px;
    cursor: pointer;
    color: var(--text-muted);
    line-height: 1;
  }
  button.star { font-size: 15px; }
  button.star.on { color: var(--star); }
  button.open { opacity: 0; flex-shrink: 0; }
  tr:hover button.open, button.open:focus-visible { opacity: 1; }
  button.star:hover, button.open:hover { background: var(--chip); color: var(--text); }
  button.star.on:hover { color: var(--star); }
  .empty-row td {
    padding: 40px;
    text-align: center;
    color: var(--text-muted);
    cursor: default;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
