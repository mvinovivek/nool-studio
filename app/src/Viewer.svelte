<script>
  import { untrack } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { slide } from 'svelte/transition'
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'
  import CaretLeft from 'phosphor-svelte/lib/CaretLeft'
  import CaretRight from 'phosphor-svelte/lib/CaretRight'
  import Check from 'phosphor-svelte/lib/Check'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import Confetti from 'phosphor-svelte/lib/Confetti'
  import MagnifyingGlassMinus from 'phosphor-svelte/lib/MagnifyingGlassMinus'
  import MagnifyingGlassPlus from 'phosphor-svelte/lib/MagnifyingGlassPlus'
  import Scan from 'phosphor-svelte/lib/Scan'
  import Warning from 'phosphor-svelte/lib/Warning'
  import { reveal, smooth } from './motion.js'
  import { parts } from './parts.js'
  import ReadBar from './ReadBar.svelte'
  import ReviewText from './ReviewText.svelte'
  import { reading } from './reading.svelte.js'

  let { project, part, onchange, onback } = $props()

  let range = $derived(parts(project)[part])
  let page = $state(untrack(() => project.current))
  let zoom = $state(100)
  let src = $state('')
  let error = $state('')
  let saving = $state(false)
  let hasScan = $derived(project.pdf_sha256 !== '')
  let isChecked = $derived(project.checked.includes(page))
  let view = $state(null) // the page's text, or null if not read yet
  let line = $state(null) // line in focus, outlined on the scan
  let size = $state(null) // natural size of the page picture
  let editing = $state(false)
  let review = $state(null)
  let confirming = $state(false)
  let rect = $derived(line === null ? null : view?.lines[line]?.box)

  // the text of the page, loaded again when an OCR run finishes or moves on
  $effect(() => {
    const wanted = page
    reading.finished
    reading.progress?.done
    let stale = false
    invoke('page_text', { page: wanted }).then(
      (v) => !stale && (view = v),
      (e) => !stale && (error = String(e)),
    )
    return () => (stale = true)
  })
  $effect(() => {
    page
    view = null
    line = null
    size = null
    confirming = false
  })

  function select(n) {
    line = n
    requestAnimationFrame(() => document.querySelector('.box')?.scrollIntoView({ behavior: smooth, block: 'center', inline: 'nearest' }))
  }

  // show the page, and remember it so the project reopens here
  $effect(() => {
    const wanted = page
    let url = ''
    let stale = false
    src = ''
    error = ''
    invoke('set_current_page', { page: wanted }).then(onchange, (e) => (error = String(e)))
    if (!untrack(() => hasScan)) return
    invoke('page_image', { page: wanted })
      .then((bytes) => {
        if (stale) return
        url = URL.createObjectURL(new Blob([bytes], { type: 'image/png' }))
        src = url
      })
      .catch((e) => !stale && (error = String(e)))
    return () => {
      stale = true
      if (url) URL.revokeObjectURL(url)
    }
  })

  const go = (n) => !editing && (page = Math.min(range.last, Math.max(range.first, n)))

  async function mark() {
    // doubtful words still open: ask once more
    if (!isChecked && !confirming && review?.doubtCount()) {
      confirming = true
      return
    }
    confirming = false
    saving = true
    const wanted = !isChecked
    try {
      onchange(await invoke('set_checked', { page, checked: wanted }))
      if (wanted) go(page + 1)
    } catch (e) {
      error = String(e)
    }
    saving = false
  }

  function key(e) {
    if (e.target.tagName === 'INPUT') return
    if (e.key === 'ArrowRight' || e.key === 'PageDown') go(page + 1)
    else if (e.key === 'ArrowLeft' || e.key === 'PageUp') go(page - 1)
    else return
    e.preventDefault()
  }
</script>

<svelte:window onkeydown={key} />

<div class="viewer">
  <header>
    <button class="quiet" onclick={onback}><ArrowLeft /><span>பகுதிகள் <small>Parts</small></span></button>
    <span class="title">பகுதி {range.number} · பக்கம் {page} <small>Pages {range.first}-{range.last} · {range.done} of {range.total} checked</small></span>
    <div class="cluster">
      <button class="quiet icon" onclick={() => go(page - 1)} disabled={editing || page <= range.first} aria-label="Previous page" title="Previous page (Left arrow)"><CaretLeft weight="bold" /></button>
      <span class="number">{page}</span>
      <button class="quiet icon" onclick={() => go(page + 1)} disabled={editing || page >= range.last} aria-label="Next page" title="Next page (Right arrow)"><CaretRight weight="bold" /></button>
    </div>
    {#if hasScan}
      <div class="cluster">
        <button class="quiet icon" onclick={() => (zoom = Math.max(50, zoom - 25))} aria-label="Zoom out"><MagnifyingGlassMinus /></button>
        <button class="quiet icon" onclick={() => (zoom = Math.min(250, zoom + 25))} aria-label="Zoom in"><MagnifyingGlassPlus /></button>
      </div>
    {/if}
    <button class={isChecked ? 'chosen' : 'primary'} aria-pressed={isChecked} onclick={mark} disabled={saving || (hasScan ? !src : !view)}>
      {#if isChecked}<CheckCircle weight="fill" />{:else}<Check weight="bold" />{/if}
      <span>{isChecked ? 'சரிபார்த்தது' : 'சரிபார்த்தேன்'} <small>{isChecked ? 'Checked (click to undo)' : 'Mark this page checked'}</small></span>
    </button>
  </header>
  <ReadBar first={range.first} last={range.last} />
  {#if confirming}
    <p class="notice bar" role="alert" transition:slide={reveal}>
      <Warning /><span class="grow">{review.doubtCount()} ஐயச் சொற்கள் பார்க்கப்படவில்லை · doubtful words not looked at.</span>
      <button onclick={mark}>ஆனாலும் குறி · Mark checked anyway</button>
      <button class="primary" onclick={() => { confirming = false; review.nextDoubt() }}>பார்க்கிறேன் · Show me</button>
    </p>
  {/if}
  {#if range.done === range.total}
    <p class="notice good bar" role="status" transition:slide={reveal}><Confetti />பகுதி {range.number} முடிந்தது. Part {range.number} is finished and saved.</p>
  {/if}
  <div class="panes" class:single={!hasScan}>
    {#if hasScan}
    <div class="paper">
      {#if error}
        <p class="error" role="alert"><Warning />{error}</p>
      {:else if src}
        <div class="sheet rise" style="width: {zoom}%">
          <img {src} alt="Page {page}" onload={(e) => (size = [e.target.naturalWidth, e.target.naturalHeight])} />
          {#if rect && size}
            <div class="box" style="left: {(rect[0] / size[0]) * 100}%; top: {(rect[1] / size[1]) * 100}%; width: {((rect[2] - rect[0]) / size[0]) * 100}%; height: {((rect[3] - rect[1]) / size[1]) * 100}%"></div>
          {/if}
        </div>
      {:else}
        <div class="waiting" role="status"><CircleNotch class="spin" /><span>பக்கம் தயாராகிறது… <small>Preparing the page</small></span></div>
      {/if}
    </div>
    {:else if error}
      <p class="error" role="alert"><Warning />{error}</p>
    {/if}
    <div class="text">
      {#if view}
        <div class="rise">
          <ReviewText bind:this={review} bind:busy={editing} {page} {view} onview={(v) => (view = v)} onselect={select} />
        </div>
      {:else}
        <div class="waiting"><Scan /><span>இந்தப் பக்கம் இன்னும் படிக்கப்படவில்லை <small>This page has not been read yet.</small></span></div>
      {/if}
    </div>
  </div>
</div>

<style>
  .viewer { height: 100vh; display: flex; flex-direction: column; }
  header { display: flex; flex-wrap: wrap; align-items: center; gap: 0.7rem; margin: 0.8rem 1rem 0; padding: 0.5rem 0.6rem; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-lg); box-shadow: var(--shadow); }
  .title { flex: 1; min-width: 10rem; font-weight: 700; line-height: 1.35; }
  .cluster { display: flex; align-items: center; background: var(--shell); border-radius: 999px; padding: 0.15rem; }
  .number { min-width: 2.2rem; text-align: center; font-weight: 700; font-variant-numeric: tabular-nums; }
  .bar { margin: 0.6rem 1rem 0; }
  .panes { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 0.8rem; padding: 0.8rem 1rem 1rem; }
  .panes.single { grid-template-columns: minmax(0, 56rem); justify-content: center; }
  .paper, .text { overflow: auto; border-radius: var(--r-lg); }
  .paper { background: var(--shell); border: 1px solid var(--line); padding: 1.2rem; }
  .text { background: var(--panel); border: 1px solid var(--line); box-shadow: var(--shadow); padding: 0 1.3rem 2rem; }
  .sheet { position: relative; margin: 0 auto; transition: width 0.45s var(--ease); }
  img { display: block; width: 100%; border-radius: 0.4rem; box-shadow: var(--shadow-lift); background: #fff; }
  .box { position: absolute; border: 2px solid #37791f; border-radius: 4px; background: #63b44326; pointer-events: none; transition: left 0.45s var(--ease), top 0.45s var(--ease), width 0.45s var(--ease), height 0.45s var(--ease); }
  .waiting { display: flex; gap: 0.9rem; align-items: center; justify-content: center; padding: 4rem 1rem; color: var(--muted); }
  .waiting :global(svg) { font-size: 2rem; color: var(--accent); }
</style>
