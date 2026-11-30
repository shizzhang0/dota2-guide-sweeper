<script lang="ts">
  import { compareMajor, defaultCutoff, patchMajors } from './filters'
  import type { Guide } from './types'

  let {
    guides,
    cutoff,
    includeUnknown,
    onChange,
  }: {
    guides: Guide[]
    cutoff: string | null
    includeUnknown: boolean
    onChange: (cutoff: string | null, includeUnknown: boolean) => void
  } = $props()

  /** 从旧到新排，柱状图从左往右读 */
  const majors = $derived(patchMajors(guides).reverse())
  const newest = $derived(majors.at(-1)?.value ?? null)
  const unknownCount = $derived(guides.filter((g) => !g.patch).length)
  const maxCount = $derived(Math.max(1, ...majors.map((m) => m.count)))
  const def = $derived(defaultCutoff(guides))

  const isClean = (major: string) => cutoff !== null && compareMajor(major, cutoff) <= 0
  const cleanCount = $derived(majors.filter((m) => isClean(m.value)).reduce((n, m) => n + m.count, 0))
  const keepCount = $derived(majors.reduce((n, m) => n + m.count, 0) - cleanCount)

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
  const previous = $derived(majors.at(-2)?.value ?? null)
  /** 保留部分里最旧的版本 */
  const keepFrom = $derived(majors.find((m) => !isClean(m.value))?.value ?? null)

  /** 点柱子：清理它和更早的；再点一次当前分界，就不按版本清理了 */
  function pick(major: string) {
    onChange(cutoff === major ? null : major, includeUnknown)
  }

  const BAR_MAX = 72
</script>

<section class="picker" aria-label="选择要清理的版本">
  <div class="intro">
    <div>
      {#if newest}
        <p class="lead">
          最新版本是 <strong class="num">{newest}</strong>。点一根柱子：它和更早版本的指南会列到下面，供你挑着取消订阅。
        </p>
        {#if def.keptPrevious && cutoff === def.cutoff && previous}
          <p class="note">
            {newest} 刚出（目前只到 {newestPatch}），很多作者还没来得及更新，所以 {previous} 的指南也先保留。
          </p>
        {/if}
      {:else}
        <p class="lead">订阅的指南标题里都没有版本号。</p>
      {/if}
    </div>
    {#if unknownCount > 0}
      <label class="unknown">
        <input
          type="checkbox"
          checked={includeUnknown}
          onchange={(e) => onChange(cutoff, e.currentTarget.checked)}
        />
        也列出标题里没有版本号的 <span class="num">{unknownCount}</span> 条
      </label>
    {/if}
  </div>

  {#if majors.length}
    <div class="legend">
      {#if cutoff !== null}
        <span class="clean-text">清理 {majors[0].value === cutoff ? cutoff : `${cutoff} 及更早`} · <span class="num">{cleanCount}</span> 条</span>
        <span class="sep" aria-hidden="true"></span>
      {/if}
      <span class="keep-text">保留{keepFrom ? ` ${keepFrom === newest ? newest : `${keepFrom} – ${newest}`}` : ''} · <span class="num">{keepCount}</span> 条</span>
    </div>
    <div class="chart" role="group" aria-label="版本分布">
      {#each majors as m (m.value)}
        {@const clean = isClean(m.value)}
        <button
          type="button"
          class="col"
          class:clean
          class:newest={m.value === newest}
          aria-pressed={cutoff === m.value}
          title="清理 {m.value} 及更早的指南"
          onclick={() => pick(m.value)}
        >
          <span class="c num">{m.count}</span>
          <span class="bar" style:height="{Math.max(3, (m.count / maxCount) * BAR_MAX)}px"></span>
          <span class="v num">{m.value}</span>
        </button>
        {#if cutoff === m.value && m.value !== newest}
          <div class="divider" aria-hidden="true"></div>
        {/if}
      {/each}
    </div>
  {/if}
</section>

<style>
  .picker {
    padding: 14px 20px 12px;
    border-bottom: 1px solid var(--line);
    background: var(--surface);
  }
  .intro {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 24px;
  }
  p { margin: 0; }
  .lead { font-size: 15px; }
  .lead strong { color: var(--fresh); font-weight: 600; }
  .note { margin-top: 2px; color: var(--muted); }
  .unknown {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
    padding-top: 2px;
    color: var(--muted);
    cursor: pointer;
    white-space: nowrap;
  }
  .unknown:hover { color: var(--ink); }

  .legend {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 12px;
    font-size: 13px;
    font-weight: 600;
  }
  .clean-text { color: var(--stale); }
  .keep-text { color: var(--fresh); }
  .legend .sep { width: 1px; height: 12px; background: var(--line); }

  .chart {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    margin-top: 6px;
    overflow-x: auto;
  }
  .col {
    all: unset;
    box-sizing: border-box;
    flex: 1 1 0;
    min-width: 30px;
    max-width: 64px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    padding: 4px 2px 2px;
    border-radius: 2px;
    cursor: pointer;
  }
  .col:hover { background: var(--hover); }
  .col:focus-visible { outline: 2px solid var(--gold); outline-offset: -2px; }
  .c { font-size: 11px; color: var(--faint); }
  .bar {
    width: 70%;
    max-width: 28px;
    border-radius: 1px 1px 0 0;
    background: color-mix(in srgb, var(--fresh) 70%, var(--surface));
  }
  .col.newest .bar { background: var(--fresh); }
  .v { font-size: 12px; font-weight: 600; color: var(--muted); }
  .col.clean .bar { background: var(--stale); }
  .col.clean .v { color: var(--stale); }
  .col.clean .c { color: color-mix(in srgb, var(--stale) 70%, var(--faint)); }
  .col:hover .v { color: var(--ink); }

  .divider {
    align-self: stretch;
    flex-shrink: 0;
    width: 0;
    margin: 0 4px;
    border-left: 1.5px dashed var(--gold);
  }
</style>
