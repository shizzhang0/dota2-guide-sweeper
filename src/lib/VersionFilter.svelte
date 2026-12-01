<script lang="ts">
  import { NO_VERSION, patchMajors } from './filters'
  import { t } from './i18n.svelte'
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

  /** 按钮上的摘要：选了从最旧开始连着的几个版本就写“x 及更早”，否则列出来，太多就写个数 */
  const picked = $derived.by(() => {
    const vs = majors.filter((m) => versions.has(m.value)).map((m) => m.value)
    if (!vs.length) return ''
    const fromOldest = vs.every((v, i) => majors[majors.length - vs.length + i].value === v)
    if (fromOldest && vs.length > 1) return t('filter.orEarlier', { v: vs[0] })
    if (vs.length <= 3) return [...vs].reverse().join(t('filter.listSep'))
    return t('filter.nVersions', { n: vs.length })
  })
  const withUnknown = $derived(versions.has(NO_VERSION))
  /** 只选了“无版本”时它就是主文字；和版本一起选时降成后面的小标签 */
  const summary = $derived(picked || (withUnknown ? t('filter.unknown') : ''))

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
        {#each options as o (o.value)}
          {#if o.value === NO_VERSION && majors.length}<div class="sep" aria-hidden="true"></div>{/if}
          <label class="opt">
            <input type="checkbox" checked={versions.has(o.value)} onchange={() => toggle(o.value)} />
            {#if o.value === NO_VERSION}
              <span class="v none">{t('filter.unknown')}</span>
            {:else}
              <span class="v num">{o.value}</span>
              {#if o.value === newest}<span class="tag">{t('filter.newest')}</span>{/if}
            {/if}
            <span class="c num">{o.count}</span>
          </label>
        {/each}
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
</style>
