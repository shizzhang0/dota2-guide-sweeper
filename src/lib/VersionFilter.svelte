<script lang="ts">
  import { NO_VERSION, patchGroups, versionSummary, type PatchGroup } from './filters'
  import { t } from './i18n.svelte'
  import type { Guide } from './types'

  let {
    guides,
    versions,
    isDefault,
    onChange,
  }: {
    guides: Guide[]
    /** 选中的版本（小版本，比如 7.42a），NO_VERSION 表示标题里没有版本号的 */
    versions: ReadonlySet<string>
    /** 当前是不是默认的范围（用户还没改过） */
    isDefault: boolean
    /** versions 为 null 表示恢复默认 */
    onChange: (versions: string[] | null) => void
  } = $props()

  let open = $state(false)
  let root: HTMLDivElement

  /** 从新到旧，最上面是最新版本 */
  const groups = $derived(patchGroups(guides))
  const newest = $derived(groups[0]?.major ?? null)
  const unknownCount = $derived(guides.filter((g) => !g.patch).length)
  /** 所有可选的值，按菜单里的顺序 */
  const allValues = $derived([
    ...groups.flatMap((g) => g.minors.map((m) => m.value)),
    ...(unknownCount > 0 ? [NO_VERSION] : []),
  ])
  /** 展开了小版本的大版本 */
  let expanded = $state<string[]>([])

  const picked = $derived(versionSummary(groups, versions))
  const withUnknown = $derived(versions.has(NO_VERSION))
  /** 只选了“无版本”时它就是主文字；和版本一起选时降成后面的小标签 */
  const summary = $derived(picked || (withUnknown ? t('filter.unknown') : ''))

  function pickedIn(g: PatchGroup) {
    return g.minors.filter((m) => versions.has(m.value)).length
  }

  function emit(next: Set<string>) {
    onChange(allValues.filter((v) => next.has(v)))
  }
  function toggle(value: string) {
    const next = new Set(versions)
    if (next.has(value)) next.delete(value)
    else next.add(value)
    emit(next)
  }
  /** 大版本：全选了就全部取消，否则全选 */
  function toggleGroup(g: PatchGroup) {
    const next = new Set(versions)
    const all = pickedIn(g) === g.minors.length
    for (const m of g.minors) {
      if (all) next.delete(m.value)
      else next.add(m.value)
    }
    emit(next)
  }
  function toggleExpand(major: string) {
    expanded = expanded.includes(major) ? expanded.filter((m) => m !== major) : [...expanded, major]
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
        <span class="sum">{summary}</span>
        {#if picked && withUnknown}<span class="extra">{t('filter.unknown')}</span>{/if}
      {:else}
        <span class="sum">{t('filter.pick')}</span>
      {/if}
      <svg viewBox="0 0 10 6" aria-hidden="true"><path d="M1 1l4 4 4-4" /></svg>
    </button>
    {#if open}
      <div class="menu" role="group" aria-label={t('filter.menuLabel')}>
        {#each groups as g (g.major)}
          {@const n = pickedIn(g)}
          {@const isOpen = expanded.includes(g.major)}
          <div class="row">
            <label class="opt">
              <input
                type="checkbox"
                checked={n === g.minors.length}
                indeterminate={n > 0 && n < g.minors.length}
                onchange={() => toggleGroup(g)}
              />
              <span class="v num">{g.major}</span>
              {#if g.major === newest}<span class="tag">{t('filter.newest')}</span>{/if}
              <span class="c num">{g.count}</span>
            </label>
            {#if g.minors.length > 1}
              <button
                type="button"
                class="exp"
                aria-expanded={isOpen}
                aria-label={t(isOpen ? 'filter.collapse' : 'filter.expand', { v: g.major })}
                title={t(isOpen ? 'filter.collapse' : 'filter.expand', { v: g.major })}
                onclick={() => toggleExpand(g.major)}
              >
                <svg viewBox="0 0 10 6" aria-hidden="true"><path d="M1 1l4 4 4-4" /></svg>
              </button>
            {:else}
              <span class="exp-space" aria-hidden="true"></span>
            {/if}
          </div>
          {#if isOpen && g.minors.length > 1}
            {#each g.minors as m (m.value)}
              <label class="opt sub">
                <input type="checkbox" checked={versions.has(m.value)} onchange={() => toggle(m.value)} />
                {#if m.value === g.major}
                  <span class="v none">{t('filter.unspecified', { v: g.major })}</span>
                {:else}
                  <span class="v num">{m.value}</span>
                {/if}
                <span class="c num">{m.count}</span>
              </label>
            {/each}
          {/if}
        {/each}
        {#if unknownCount > 0}
          {#if groups.length}<div class="sep" aria-hidden="true"></div>{/if}
          <div class="row">
            <label class="opt">
              <input type="checkbox" checked={withUnknown} onchange={() => toggle(NO_VERSION)} />
              <span class="v none">{t('filter.unknown')}</span>
              <span class="c num">{unknownCount}</span>
            </label>
            <span class="exp-space" aria-hidden="true"></span>
          </div>
        {/if}
        {#if !isDefault}
          <div class="foot">
            <button type="button" class="link" onclick={() => onChange(null)}>{t('filter.reset')}</button>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .vfilter {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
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
  /* 附带选中的“无版本”：和菜单里一样灰、小一号，不和版本号抢 */
  .extra {
    padding: 1px 6px;
    border-radius: 2px;
    font-size: 12px;
    font-weight: 500;
    color: var(--muted);
    background: var(--hover);
    border: 1px solid var(--line);
  }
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
    min-width: 230px;
    width: max-content;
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
  .row { display: flex; align-items: center; gap: 2px; }
  .row .opt { flex: 1; min-width: 0; }
  /* 小版本：缩进到大版本的数字下面，字小一号 */
  .opt.sub { padding: 4px 10px 4px 34px; margin-right: 26px; font-size: 13px; }
  .opt.sub .v { font-weight: 500; }
  .exp, .exp-space { flex-shrink: 0; width: 24px; height: 26px; }
  .exp {
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    border-radius: 2px;
    background: transparent;
  }
  .exp:hover { background: var(--hover); }
  .exp svg { width: 9px; height: 6px; fill: none; stroke: var(--muted); stroke-width: 1.5; transition: transform 0.15s; }
  .exp:hover svg { stroke: var(--ink); }
  .exp[aria-expanded='true'] svg { transform: rotate(180deg); }
  .v { font-weight: 600; white-space: nowrap; }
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
</style>
