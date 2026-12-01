<script lang="ts">
  import { defaultVersions, NO_VERSION, patchMajors } from './filters'
  import type { Guide } from './types'

  let {
    guides,
    versions,
    isDefault,
    onChange,
  }: {
    guides: Guide[]
    /** 选中的版本，NO_VERSION 表示标题里没有版本号的 */
    versions: ReadonlySet<string>
    /** 当前是不是默认的范围（用户还没改过） */
    isDefault: boolean
    /** versions 为 null 表示恢复默认 */
    onChange: (versions: string[] | null) => void
  } = $props()

  let open = $state(false)
  let root: HTMLDivElement

  /** 从新到旧，最上面是最新版本 */
  const majors = $derived(patchMajors(guides))
  const newest = $derived(majors[0]?.value ?? null)
  const unknownCount = $derived(guides.filter((g) => !g.patch).length)
  const options = $derived([
    ...majors,
    ...(unknownCount > 0 ? [{ value: NO_VERSION, count: unknownCount }] : []),
  ])
  const def = $derived(defaultVersions(guides))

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

  const total = $derived(options.filter((o) => versions.has(o.value)).reduce((n, o) => n + o.count, 0))

  /** 按钮上的摘要：选了从最旧开始连着的几个版本就写“x 及更早”，否则列出来，太多就写个数 */
  const summary = $derived.by(() => {
    const picked = majors.filter((m) => versions.has(m.value)).map((m) => m.value)
    const parts: string[] = []
    if (picked.length) {
      const fromOldest = picked.every((v, i) => majors[majors.length - picked.length + i].value === v)
      if (fromOldest && picked.length > 1) parts.push(`${picked[0]} 及更早`)
      else if (picked.length <= 3) parts.push([...picked].reverse().join('、'))
      else parts.push(`${picked.length} 个版本`)
    }
    if (versions.has(NO_VERSION)) parts.push('无版本')
    return parts.join(' + ')
  })

  function toggle(value: string) {
    const next = new Set(versions)
    if (next.has(value)) next.delete(value)
    else next.add(value)
    onChange(options.map((o) => o.value).filter((v) => next.has(v)))
  }

  function onWindowPointer(e: PointerEvent) {
    if (open && !root.contains(e.target as Node)) open = false
  }
  function onKey(e: KeyboardEvent) {
    if (open && e.key === 'Escape') {
      open = false
      root.querySelector<HTMLButtonElement>('.trigger')?.focus()
    }
  }
</script>

<svelte:window onpointerdown={onWindowPointer} onkeydown={onKey} />

<div class="vfilter" bind:this={root}>
  <span class="lbl">清理</span>
  <div class="dropdown">
    <button
      type="button"
      class="trigger"
      class:empty={!summary}
      aria-haspopup="true"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      {#if summary}
        <span class="sum">{summary}</span><span class="n num">· {total} 条</span>
      {:else}
        <span class="sum">选择版本</span>
      {/if}
      <svg viewBox="0 0 10 6" aria-hidden="true"><path d="M1 1l4 4 4-4" /></svg>
    </button>
    {#if open}
      <div class="menu" role="group" aria-label="要清理的版本">
        {#each options as o (o.value)}
          {#if o.value === NO_VERSION && majors.length}<div class="sep" aria-hidden="true"></div>{/if}
          <label class="opt">
            <input type="checkbox" checked={versions.has(o.value)} onchange={() => toggle(o.value)} />
            {#if o.value === NO_VERSION}
              <span class="v none" title="标题里没有版本号、没法按版本判断的指南">无版本</span>
            {:else}
              <span class="v num">{o.value}</span>
              {#if o.value === newest}<span class="tag">最新</span>{/if}
            {/if}
            <span class="c num">{o.count}</span>
          </label>
        {/each}
        {#if !isDefault}
          <div class="foot">
            <button type="button" class="link" onclick={() => onChange(null)}>恢复默认</button>
          </div>
        {/if}
      </div>
    {/if}
  </div>
  {#if isDefault && def.keptPrevious && previous}
    <span class="note">{newest} 刚出（只到 {newestPatch}），{previous} 也先保留</span>
  {/if}
</div>

<style>
  .vfilter {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .lbl { color: var(--muted); white-space: nowrap; }
  .dropdown { position: relative; flex-shrink: 0; }
  .trigger {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    background: var(--raised);
    font-weight: 600;
    white-space: nowrap;
  }
  .trigger.empty .sum { color: var(--muted); font-weight: 500; }
  .trigger .n { color: var(--muted); font-weight: 500; }
  .trigger svg {
    width: 10px;
    height: 6px;
    margin-left: 4px;
    fill: none;
    stroke: var(--gold);
    stroke-width: 1.5;
  }
  .trigger[aria-expanded='true'] { border-color: var(--gold); }
  .trigger[aria-expanded='true'] svg { transform: rotate(180deg); }

  .menu {
    position: absolute;
    z-index: 20;
    top: calc(100% + 4px);
    left: 0;
    width: 200px;
    max-height: 60vh;
    overflow-y: auto;
    padding: 4px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.45);
  }
  .opt {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 10px;
    border-radius: 2px;
    cursor: pointer;
  }
  .opt:hover { background: var(--hover); }
  .v { font-weight: 600; }
  /* 不是版本号：和版本号区分开，用普通字重、灰一点 */
  .v.none { color: var(--muted); font-size: 13px; font-weight: 500; }
  .tag {
    padding: 0 5px;
    border-radius: 2px;
    font-size: 11px;
    color: var(--fresh);
    background: color-mix(in srgb, var(--fresh) 15%, transparent);
  }
  .c { margin-left: auto; padding-left: 16px; color: var(--muted); font-size: 13px; }
  .sep { height: 1px; margin: 3px 10px; background: var(--line-soft); }
  .foot {
    display: flex;
    justify-content: flex-end;
    margin-top: 4px;
    padding: 6px 10px 4px;
    border-top: 1px solid var(--line);
  }
  .note {
    overflow: hidden;
    margin-left: 8px;
    color: var(--faint);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
