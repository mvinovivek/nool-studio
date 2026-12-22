<script>
  // The page's text, line by line, with doubtful words marked. Every change is saved at once and can be undone.
  import { invoke } from '@tauri-apps/api/core'
  import { slide } from 'svelte/transition'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import ArrowUUpLeft from 'phosphor-svelte/lib/ArrowUUpLeft'
  import CaretDown from 'phosphor-svelte/lib/CaretDown'
  import Check from 'phosphor-svelte/lib/Check'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import MagnifyingGlass from 'phosphor-svelte/lib/MagnifyingGlass'
  import PencilSimple from 'phosphor-svelte/lib/PencilSimple'
  import Plus from 'phosphor-svelte/lib/Plus'
  import Warning from 'phosphor-svelte/lib/Warning'
  import X from 'phosphor-svelte/lib/X'
  import { reveal, smooth } from './motion.js'
  import TamilInput from './TamilInput.svelte'

  let { page, view, onview, onselect, busy = $bindable(false) } = $props()

  let open = $state(null) // { line, word } being decided
  let typed = $state('')
  let editing = $state(null) // { line, add } whole line being typed
  let draft = $state('')
  let error = $state('')

  // the same rule as the checks: an accepted spelling is the longest run of Tamil letters in the word
  const tamil = (t) => (t.match(/[\u0b80-\u0bff]+/g) ?? []).reduce((a, b) => ([...b].length > [...a].length ? b : a), '')
  let accepted = $derived(new Set(view.accepted))
  // headers and page numbers are left out of the book, so their doubts do not matter
  const furniture = new Set(['header', 'page_number', 'noise'])
  const doubtful = (w, l) => w.level > 0 && !accepted.has(tamil(w.t)) && !furniture.has(l.role)
  let doubts = $derived(view.lines.flatMap((l, line) => l.words.flatMap((w, word) => (doubtful(w, l) ? [{ line, word }] : []))))

  const roles = [
    ['prose', 'உரைநடை · Text'], ['verse', 'பாடல் · Verse'], ['gloss', 'உரை விளக்கம் · Commentary'], ['anvaya', 'அந்வயம் · Word order'],
    ['quote', 'மேற்கோள் · Quotation'], ['source', 'மூலம் · Source'], ['heading', 'தலைப்பு · Heading'], ['footnote', 'அடிக்குறிப்பு · Footnote'],
    ['header', 'பக்கத் தலைப்பு · Page header'], ['page_number', 'பக்க எண் · Page number'], ['noise', 'தேவையில்லை · Not text'],
  ]

  const reasons = {
    'only the second reader saw this line': 'இந்த வரியை ஒரு வாசிப்பு மட்டுமே கண்டது',
    'this text could not be placed on the page': 'இந்தச் சொற்களைப் பக்கத்தில் எங்கும் பொருத்த முடியவில்லை',
    'letters in an impossible order': 'எழுத்துகள் அமைய முடியாத வரிசையில் உள்ளன',
    'letters from another script': 'வேறு மொழி எழுத்துகள் உள்ளன',
    'the two readers differ; only the second is a known word': 'இரு வாசிப்புகள் வேறுபடுகின்றன; இரண்டாவது மட்டுமே தெரிந்த சொல்',
    'the two readers differ and neither is a known word': 'இரு வாசிப்புகள் வேறுபடுகின்றன; இரண்டும் தெரியாத சொற்கள்',
    'the two readers differ; both are words': 'இரு வாசிப்புகள் வேறுபடுகின்றன; இரண்டும் சொற்களே',
    'the joining consonant does not match the next word': 'ஒற்று அடுத்த சொல்லுடன் பொருந்தவில்லை',
    'this line does not rhyme with the other three': 'இந்த அடியில் எதுகை பொருந்தவில்லை',
    'not a word the app knows': 'செயலிக்குத் தெரியாத சொல்',
    "this page was not found in your text; this is the app's own weaker reading": 'உங்கள் உரையில் இந்தப் பக்கம் கிடைக்கவில்லை; இது செயலியின் வாசிப்பு',
  }

  $effect(() => {
    page
    open = editing = null
    error = ''
  })
  $effect(() => {
    busy = editing !== null
  })

  async function send(command, args) {
    error = ''
    const wanted = page
    try {
      const next = await invoke(command, { page: wanted, ...args })
      if (wanted === page) onview(next)
      return true
    } catch (e) {
      error = String(e)
      return false
    }
  }

  function choose(line, word) {
    open = { line, word }
    editing = null
    typed = view.lines[line].words[word].t
    onselect(line)
  }

  async function decide(text) {
    const at = open
    if (await send('edit_text', { edit: { kind: 'word', ...at, text } })) open = null
  }

  async function everywhere() {
    const word = tamil(view.lines[open.line].words[open.word].t)
    if (await send('accept_word', { word, accept: true })) open = null
  }

  function editLine(line, add = false) {
    editing = { line, add }
    open = null
    draft = add ? '' : view.lines[line].words.map((w) => w.t).join(' ')
    onselect(line)
  }

  async function saveLine(e) {
    e.preventDefault()
    const { line, add } = editing
    const edit = add ? { kind: 'add', after: line, text: draft } : { kind: 'line', line, text: draft }
    if (await send('edit_text', { edit })) editing = null
  }

  export function nextDoubt() {
    if (!doubts.length) return
    const after = doubts.find((d) => !open || d.line > open.line || (d.line === open.line && d.word > open.word)) ?? doubts[0]
    choose(after.line, after.word)
    document.getElementById(`line-${after.line}`)?.scrollIntoView({ behavior: smooth, block: 'center' })
  }

  export const doubtCount = () => doubts.length

  function key(e) {
    if (e.key === 'F8') nextDoubt()
    else if ((e.ctrlKey || e.metaKey) && e.key === 'z' && e.target.tagName !== 'INPUT') send('undo_text')
    else if (e.key === 'Escape') open = editing = null
    else return
    e.preventDefault()
  }
</script>

<svelte:window onkeydown={key} />

<div class="tools">
  <button class="primary" onclick={nextDoubt} disabled={!doubts.length}><MagnifyingGlass /><span>அடுத்த ஐயம் · Next doubtful word ({doubts.length}) <small>F8</small></span></button>
  <button onclick={() => send('undo_text')} disabled={!view.can_undo}><ArrowUUpLeft /><span>செயல்தவிர் · Undo <small>Ctrl+Z</small></span></button>
</div>
{#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}

<ol>
  {#each view.lines as l, line (line)}
    <li id="line-{line}" class:furniture={furniture.has(l.role)}>
      {#if editing && editing.line === line && !editing.add}
        {@render lineForm()}
      {:else}
        <p class={l.role || 'prose'}>
          {#each l.words as w, word (word)}
            {#if doubtful(w, l)}
              <button class="word l{w.level}" class:current={open?.line === line && open?.word === word} onclick={() => choose(line, word)}>{w.t}</button>{' '}
            {:else}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (keyboard users edit the line) -->
              <span class="plain" title="Click to correct" onclick={() => choose(line, word)}>{w.t}</span>{' '}
            {/if}
          {/each}
          <button class="pen quiet icon" onclick={() => editLine(line)} aria-label="Edit this line" title="Edit this line"><PencilSimple /></button>
        </p>
      {/if}

      {#if open?.line === line && l.words[open.word]}
        {@const w = l.words[open.word]}
        <div class="decide" transition:slide={reveal}>
          {#if doubtful(w, l)}<ul>{#each w.why as why (why)}<li>{reasons[why] ?? why}{#if reasons[why]}{' '}<span>({why})</span>{/if}</li>{/each}</ul>{/if}
          <div class="row">
            {#each w.suggest as s (s)}<button onclick={() => decide(w.t.replace(tamil(w.t), () => s))}><ArrowRight />{s}</button>{/each}
            {#if doubtful(w, l)}
              <button class="primary" onclick={() => decide(w.t)}><Check weight="bold" />சரி · It is right</button>
              {#if tamil(w.t)}<button onclick={everywhere}><CheckCircle />எங்கும் சரி · Right everywhere</button>{/if}
            {/if}
          </div>
          <form class="row" onsubmit={(e) => { e.preventDefault(); decide(typed) }}>
            <TamilInput bind:value={typed} label="Correct word" focus />
            <button>திருத்து · Change</button>
            <button type="button" class="quiet" onclick={() => (open = null)}><X />மூடு · Close</button>
          </form>
        </div>
      {/if}

      {#if editing && editing.line === line}
        {#if !editing.add}
          <label class="kind">வரி வகை · Kind of line
            <select value={l.role || 'prose'} onchange={(e) => send('edit_text', { edit: { kind: 'role', line, role: e.target.value } })}>
              {#each roles as [value, label] (value)}<option {value}>{label}</option>{/each}
            </select>
          </label>
        {/if}
        {#if editing.add}{@render lineForm()}{:else}
          <button class="add" onclick={() => editLine(line, true)}><Plus />விடுபட்ட வரி · Add a missing line below</button>
        {/if}
      {/if}
    </li>
  {/each}
</ol>

{#if view.accepted.length}
  <details>
    <summary><CaretDown />எங்கும் சரி என்றவை · Accepted everywhere ({view.accepted.length})</summary>
    <div class="row">
      {#each view.accepted as word (word)}
        <button onclick={() => send('accept_word', { word, accept: false })} title="Take it back">{word}<X /></button>
      {/each}
    </div>
  </details>
{/if}

{#snippet lineForm()}
  <form class="row line" onsubmit={saveLine}>
    <TamilInput bind:value={draft} label={editing.add ? 'New line' : 'Line text'} focus />
    <button class="primary">சேமி · Save</button>
    <button type="button" onclick={() => (editing = null)}>ரத்து · Cancel</button>
    {#if !editing.add}<small>Saving an empty line removes it.</small>{/if}
  </form>
{/snippet}

<style>
  .tools button { min-height: 2.4rem; padding: 0.25rem 0.9rem; font-size: 0.82rem; }
  .tools { position: sticky; top: 0; z-index: 1; display: flex; flex-wrap: wrap; gap: 0.5rem; background: var(--panel); padding: 1.1rem 0 0.8rem; border-bottom: 1px solid var(--line); }
  ol { list-style: none; margin: 0.8rem 0 0; padding: 0; }
  ol > li { position: relative; border-radius: var(--r-sm); padding: 0.1rem 2.5rem 0.1rem 0.4rem; transition: background-color 0.35s var(--ease); scroll-margin-block: 6rem; }
  ol > li:hover { background: color-mix(in srgb, var(--tint) 55%, transparent); }
  p { margin: 0.25rem 0; line-height: 2.15; font-size: 1.05rem; }
  .plain { border-radius: 6px; cursor: text; }
  .plain:hover { background: var(--tint); box-shadow: 0 0 0 1px var(--line); }
  .word { display: inline; min-height: 0; padding: 0.05rem 0.25rem; border: 0; border-bottom: 3px solid; border-radius: 6px 6px 3px 3px; font-weight: 500; }
  .word.l1, .word.l1:hover:not(:disabled) { background: var(--doubt1); border-color: var(--doubt1-line); }
  .word.l2, .word.l2:hover:not(:disabled) { background: var(--doubt2); border-color: var(--doubt2-line); }
  .word.l3, .word.l3:hover:not(:disabled) { background: var(--doubt3); border-color: var(--doubt3-line); }
  .word.current { outline: 3px solid var(--accent); outline-offset: 2px; }
  .pen { position: absolute; top: 0.55rem; right: 0.2rem; width: 2rem; min-height: 2rem; color: var(--muted); opacity: 0.45; }
  li:hover .pen, .pen:focus-visible { opacity: 1; }
  .decide { background: var(--shell); border: 1px solid var(--line); border-radius: var(--r-md); padding: 0.8rem 1rem; margin: 0.2rem 0 0.7rem; }
  p.verse, p.quote { padding-left: 2rem; }
  p.heading { font-weight: 700; text-align: center; }
  p.source { text-align: right; }
  p.footnote { font-size: 0.9rem; }
  li.furniture p { color: var(--muted); font-size: 0.85rem; }
  .kind { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; font-size: 0.85rem; font-weight: 600; margin: 0.4rem 0; }
  .decide ul { margin: 0 0 0.6rem; padding-left: 1.1rem; font-size: 0.82rem; color: var(--muted); }
  .row { margin: 0.4rem 0; }
  form.row { align-items: flex-start; }
  .line :global(.typing) { flex-basis: 100%; }
  .line small { flex-basis: 100%; }
  .add { font-size: 0.85rem; border-style: dashed; margin-bottom: 0.4rem; }
  summary { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; margin-top: 1.2rem; font-weight: 600; font-size: 0.9rem; list-style: none; }
  details[open] summary :global(svg) { transform: rotate(180deg); }
  summary :global(svg) { transition: transform 0.35s var(--ease); }
</style>
