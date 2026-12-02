<script lang="ts" module>
  export interface Option {
    value: string
    label: string
    count: number
  }
</script>

<script lang="ts">
  import { t } from './i18n.svelte'

  let {
    options,
    hidden,
    label,
    searchable = false,
    onChange,
  }: {
    /** 这一列出现过的值，按菜单里的顺序 */
    options: Option[]
    /** 取消勾选、不显示的值 */
    hidden: ReadonlySet<string>
    /** 漏斗的提示文字，比如“筛选英雄” */
    label: string
    /** 选项多（英雄）时在菜单顶上放搜索框 */
    searchable?: boolean
    onChange: (hidden: string[]) => void
  } = $props()

  let open = $state(false)
  let root: HTMLDivElement
  let trigger: HTMLButtonElement
  let menuTop = $state(0)
  let menuLeft = $state(0)
  let query = $state('')

  /** 只算列表里还有的值；别的（比如换了版本范围后不见了的）不算在筛选里 */
  const active = $derived(options.some((o) => hidden.has(o.value)))
  const matched = $derived.by(() => {
    const q = query.trim().toLowerCase()
    if (!q) return options
    return options.filter((o) => o.label.toLowerCase().includes(q) || o.value.toLowerCase().includes(q))
  })
  const shownCount = $derived(matched.filter((o) => !hidden.has(o.value)).length)

  function toggleOpen() {
    if (!open) {
      const r = trigger.getBoundingClientRect()
      menuTop = r.bottom + 4
      menuLeft = Math.max(8, Math.min(r.right - 120, window.innerWidth - 240))
      query = ''
    }
    open = !open
  }

  function toggle(value: string) {
    const next = new Set(hidden)
    if (next.has(value)) next.delete(value)
    else next.add(value)
    onChange([...next])
  }

  /** 只看这一个：其余的都取消勾选 */
  function only(value: string) {
    onChange(options.map((o) => o.value).filter((v) => v !== value))
  }

  /** 全选：（搜索结果里的）都勾上了就全部取消，否则全部勾上 */
  function toggleAll() {
    const next = new Set(hidden)
    const allShown = shownCount === matched.length
    for (const o of matched) {
      if (allShown) next.add(o.value)
      else next.delete(o.value)
    }
    onChange([...next])
  }

  function onWindowPointer(e: PointerEvent) {
    if (open && !root.contains(e.target as Node)) open = false
  }
  function onKey(e: KeyboardEvent) {
    if (open && e.key === 'Escape') {
      open = false
      trigger.focus()
    }
  }
</script>

<svelte:window onpointerdown={onWindowPointer} onkeydown={onKey} onresize={() => (open = false)} />

<div class="cfilter" bind:this={root}>
  <!-- 表头里的漏斗；这一列有筛选时变成金色 -->
  <button
    type="button"
    class="trigger"
    class:changed={active}
    aria-haspopup="true"
    aria-expanded={open}
    aria-label={active ? t('facet.changed', { name: label }) : label}
    title={active ? t('facet.changed', { name: label }) : label}
    bind:this={trigger}
    onclick={toggleOpen}
  >
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 3.5h11l-4.3 5v4l-2.4-1.2V8.5z" /></svg>
  </button>
  {#if open}
    <!-- 表格是可以滚动的容器，菜单用 fixed 定位，免得被裁掉 -->
    <div class="menu" role="group" aria-label={label} style:top="{menuTop}px" style:left="{menuLeft}px">
      {#if searchable}
        <!-- 打开菜单就能直接打字搜 -->
        <input type="search" class="q" placeholder={t('facet.search')} aria-label={t('facet.search')} bind:value={query} {@attach (el) => el.focus()} />
      {/if}
      {#if matched.length}
        <label class="opt all">
          <input
            type="checkbox"
            checked={shownCount === matched.length}
            indeterminate={shownCount > 0 && shownCount < matched.length}
            onchange={toggleAll}
          />
          <span class="v">{t('facet.all')}</span>
        </label>
        <div class="sep" aria-hidden="true"></div>
        <div class="list">
          {#each matched as o (o.value)}
            <div class="row">
              <label class="opt">
                <input type="checkbox" checked={!hidden.has(o.value)} onchange={() => toggle(o.value)} />
                {#if o.value}
                  <span class="v">{o.label}</span>
                {:else}
                  <!-- 没有值：画一条横线（字体里的“—”太短），屏幕阅读器读“—” -->
                  <span class="v blank" aria-label="—"></span>
                {/if}
                <span class="c num">{o.count}</span>
              </label>
              <!-- 鼠标移上去才出现，点一下只看这一个 -->
              <button type="button" class="only" onclick={() => only(o.value)}>{t('facet.only')}</button>
            </div>
          {/each}
        </div>
      {:else}
        <p class="nothing">{t('facet.noOption')}</p>
      {/if}
      {#if active}
        <div class="foot">
          <button type="button" class="link" onclick={() => onChange([])}>{t('facet.clear')}</button>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .cfilter { display: flex; align-items: center; flex-shrink: 0; }
  .trigger {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 2px;
    background: transparent;
  }
  .trigger:hover, .trigger[aria-expanded='true'] { background: var(--hover); }
  .trigger svg { width: 13px; height: 13px; fill: none; stroke: var(--muted); stroke-width: 1.4; stroke-linejoin: round; }
  .trigger:hover svg { stroke: var(--ink); }
  .trigger.changed svg { stroke: var(--gold); fill: color-mix(in srgb, var(--gold) 30%, transparent); }

  .menu {
    position: fixed;
    z-index: 20;
    /* 在表头里面，不继承表头的字号、粗细 */
    font-size: 14px;
    font-weight: 400;
    color: var(--ink);
    width: 220px;
    padding: 4px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--raised);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.45);
  }
  .q { width: 100%; box-sizing: border-box; margin: 2px 0 4px; }
  .list { max-height: min(50vh, 340px); overflow-y: auto; }
  .opt {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 10px;
    border-radius: 2px;
    cursor: pointer;
  }
  .opt:hover { background: var(--hover); }
  .row { position: relative; }
  .only {
    position: absolute;
    top: 50%;
    right: 6px;
    transform: translateY(-50%);
    display: none;
    padding: 1px 6px;
    border: 1px solid var(--line);
    border-radius: 2px;
    background: var(--raised);
    color: var(--gold);
    font-size: 12px;
  }
  .row:hover .only, .only:focus-visible { display: block; }
  .only:hover { border-color: var(--gold); }
  .v { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .opt.all .v { color: var(--muted); font-size: 13px; }
  .v.blank { width: 18px; height: 1.5px; background: var(--muted); }
  .c { margin-left: auto; padding-left: 16px; color: var(--muted); font-size: 13px; }
  .sep { height: 1px; margin: 3px 10px; background: var(--line-soft); }
  .nothing { margin: 8px 10px; color: var(--muted); font-size: 13px; }
  .foot {
    display: flex;
    justify-content: flex-end;
    margin-top: 4px;
    padding: 6px 10px 4px;
    border-top: 1px solid var(--line);
  }
</style>
