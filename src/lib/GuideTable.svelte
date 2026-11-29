<script lang="ts">
  import type { Guide } from './types'
  import { formatDate, languageLabel } from './format'

  let { guides }: { guides: Guide[] } = $props()

  type SortKey = 'hero' | 'language' | 'title' | 'timeUpdated' | 'timeSubscribed' | 'upvotes'
  const columns: { key: SortKey; label: string; cls: string }[] = [
    { key: 'hero', label: '英雄', cls: 'col-hero' },
    { key: 'language', label: '语言', cls: 'col-lang' },
    { key: 'title', label: '标题', cls: 'col-title' },
    { key: 'timeUpdated', label: '更新时间', cls: 'col-date' },
    { key: 'timeSubscribed', label: '订阅时间', cls: 'col-date' },
    { key: 'upvotes', label: '赞 / 踩', cls: 'col-votes' },
  ]

  let sortKey = $state<SortKey>('timeSubscribed')
  let sortDesc = $state(true)

  function toggleSort(key: SortKey) {
    if (sortKey === key) {
      sortDesc = !sortDesc
    } else {
      sortKey = key
      // 时间和赞默认从大到小，文字默认从 A 到 Z
      sortDesc = key === 'timeUpdated' || key === 'timeSubscribed' || key === 'upvotes'
    }
  }

  const sorted = $derived.by(() => {
    const dir = sortDesc ? -1 : 1
    return [...guides].sort((a, b) => {
      const va = a[sortKey] ?? ''
      const vb = b[sortKey] ?? ''
      const c = typeof va === 'number' && typeof vb === 'number'
        ? va - vb
        : String(va).localeCompare(String(vb), 'zh-CN')
      return c * dir || a.id - b.id
    })
  })
</script>

<div class="table-wrap">
  <table>
    <thead>
      <tr>
        {#each columns as col (col.key)}
          <th class={col.cls} aria-sort={sortKey === col.key ? (sortDesc ? 'descending' : 'ascending') : 'none'}>
            <button type="button" onclick={() => toggleSort(col.key)}>
              {col.label}
              <span class="sort-mark">{sortKey === col.key ? (sortDesc ? '▼' : '▲') : ''}</span>
            </button>
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted as g (g.id)}
        <tr>
          <td class="col-hero">{g.hero ?? '—'}</td>
          <td class="col-lang"><span class="lang">{languageLabel(g.language)}</span></td>
          <td class="col-title" title={g.title}>{g.title}</td>
          <td class="col-date num">{formatDate(g.timeUpdated)}</td>
          <td class="col-date num">{formatDate(g.timeSubscribed)}</td>
          <td class="col-votes num">
            <span class="up">{g.upvotes}</span> / <span class="down">{g.downvotes}</span>
          </td>
        </tr>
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
  th button {
    all: unset;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    padding: 8px 10px;
    font-weight: 600;
    color: var(--text-muted);
    cursor: pointer;
    user-select: none;
  }
  th button:hover { color: var(--text); }
  th button:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .sort-mark { font-size: 10px; color: var(--accent); }
  td {
    padding: 7px 10px;
    border-bottom: 1px solid var(--border-subtle);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  tbody tr:hover { background: var(--row-hover); }
  .num { font-variant-numeric: tabular-nums; }
  .col-hero { width: 150px; }
  .col-lang { width: 72px; }
  .col-title { width: auto; }
  .col-date { width: 112px; }
  .col-votes { width: 110px; }
  .lang {
    display: inline-block;
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--chip);
    font-size: 12px;
  }
  .up { color: var(--positive); }
  .down { color: var(--text-muted); }
</style>
