<script lang="ts">
  import { defaultCutoff, patchMajors } from './filters'
  import type { Guide } from './types'

  let {
    guides,
    cutoff,
    includeUnknown,
    isDefault,
    onChange,
  }: {
    guides: Guide[]
    cutoff: string | null
    includeUnknown: boolean
    /** 当前是不是默认的范围（用户还没改过） */
    isDefault: boolean
    onChange: (cutoff: string | null, includeUnknown: boolean) => void
  } = $props()

  /** 从新到旧，下拉框里最上面是最新版本 */
  const majors = $derived(patchMajors(guides))
  const newest = $derived(majors[0]?.value ?? null)
  const oldest = $derived(majors.at(-1)?.value ?? null)
  const unknownCount = $derived(guides.filter((g) => !g.patch).length)
  /** 每个选项清理的条数：这个版本和更早版本加起来 */
  const totals = $derived(majors.map((_, i) => majors.slice(i).reduce((n, m) => n + m.count, 0)))
  const def = $derived(defaultCutoff(guides))

  /** 最新版本已经出到哪个小版本了，比如 "7.42a" */
  const newestPatch = $derived.by(() => {
    if (!newest) return null
    const letters = guides
      .map((g) => g.patch?.match(/^(\d+\.\d+)([a-z]?)$/))
      .filter((m): m is RegExpMatchArray => !!m && m[1] === newest)
      .map((m) => m[2])
    const top = letters.sort().at(-1)
    return top ? `${newest}${top}` : newest
  })
  const previous = $derived(majors[1]?.value ?? null)
</script>

<div class="vfilter">
  {#if majors.length}
    <label class="field">
      <span class="lbl">清理</span>
      <select
        value={cutoff ?? ''}
        onchange={(e) => onChange(e.currentTarget.value || null, includeUnknown)}
        title="这个版本和更早版本的指南会列到下面"
      >
        {#each majors as m, i (m.value)}
          <option value={m.value}>
            {m.value === newest && majors.length > 1 ? '全部版本' : m.value === oldest ? m.value : `${m.value} 及更早`} · {totals[i]} 条
          </option>
        {/each}
        <option value="">不按版本</option>
      </select>
    </label>
  {/if}
  {#if unknownCount > 0}
    <label class="unknown" title="标题里没有版本号、没法按版本判断的指南">
      <input type="checkbox" checked={includeUnknown} onchange={(e) => onChange(cutoff, e.currentTarget.checked)} />
      {majors.length ? '加上' : '列出'}无版本的 · <span class="num">{unknownCount}</span> 条
    </label>
  {/if}
  {#if isDefault && def.keptPrevious && previous}
    <span class="note">{newest} 刚出（只到 {newestPatch}），{previous} 也先保留</span>
  {/if}
</div>

<style>
  .vfilter {
    display: flex;
    align-items: center;
    gap: 16px;
    min-width: 0;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .lbl { color: var(--muted); white-space: nowrap; }
  select {
    appearance: none;
    padding: 5px 30px 5px 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background:
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%23c9a45c' stroke-width='1.5'/%3E%3C/svg%3E")
        no-repeat right 10px center / 10px 6px,
      var(--raised);
    color: var(--ink);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  select:hover { border-color: var(--muted); }
  select:focus-visible { outline: none; border-color: var(--gold); }
  option { background: var(--raised); color: var(--ink); font-weight: 500; }
  .unknown {
    display: flex;
    align-items: center;
    gap: 7px;
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
  }
  .unknown:hover { color: var(--ink); }
  .note {
    overflow: hidden;
    color: var(--faint);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
