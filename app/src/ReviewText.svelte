<script>
  // The page's text, line by line, with doubtful words marked. Every change is saved at once and can be undone.
  import { invoke } from '@tauri-apps/api/core'
  import { slide } from 'svelte/transition'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import ArrowUUpLeft from 'phosphor-svelte/lib/ArrowUUpLeft'
  import Trash from 'phosphor-svelte/lib/Trash'
  import Scissors from 'phosphor-svelte/lib/Scissors'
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
  import LayoutText from './LayoutText.svelte'
  import { pane } from './typing.svelte.js'
  import { roles } from './roles.js'
  import { t } from './settings.svelte.js'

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


  // why a word is marked, as checks.rs says it, and in Tamil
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
  const reason = (why) => t(reasons[why] ?? why, why)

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

  async function splitHere() {
    if (await send('edit_text', { edit: { kind: 'split', ...open } })) open = null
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
    pane.mode = 'correct'
    const after = doubts.find((d) => !open || d.line > open.line || (d.line === open.line && d.word > open.word)) ?? doubts[0]
    choose(after.line, after.word)
    document.getElementById(`line-${after.line}`)?.scrollIntoView({ behavior: smooth, block: 'center' })
  }

  export const doubtCount = () => doubts.length

  function key(e) {
    if (e.defaultPrevented) return
    if (e.key === 'F8') nextDoubt()
    else if ((e.ctrlKey || e.metaKey) && e.key === 'z' && e.target.tagName !== 'INPUT') send('undo_text')
    else if (e.key === 'Escape') open = editing = null
    else return
    e.preventDefault()
  }
</script>

<svelte:window onkeydown={key} />

<div class="tools">
  <div class="tabs" role="tablist">
    <button role="tab" aria-selected={pane.mode === 'correct'} onclick={() => (pane.mode = 'correct')}>{t('சொற்கள்', 'Words')}</button>
    <button role="tab" aria-selected={pane.mode === 'layout'} onclick={() => { open = editing = null; pane.mode = 'layout' }}>{t('வடிவமைப்பு', 'Layout')}</button>
  </div>
  <span class="grow"></span>
  <button class="primary" onclick={nextDoubt} disabled={!doubts.length} title="F8"><MagnifyingGlass />{t('அடுத்த ஐயம்', 'Next doubt')} ({doubts.length})</button>
  <button class="icon" onclick={() => send('undo_text')} disabled={!view.can_undo} aria-label={t('செயல்தவிர்', 'Undo')} title={t('செயல்தவிர் (Ctrl+Z)', 'Undo (Ctrl+Z)')}><ArrowUUpLeft /></button>
</div>
{#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}

{#if pane.mode === 'layout'}
  <LayoutText {view} {send} {onselect} />
{:else}

<ol>
  {#each view.lines as l, line (line)}
    <li id="line-{line}" class:furniture={furniture.has(l.role)} class:start={view.starts[line]}>
      {#if editing && editing.line === line && !editing.add}
        {@render lineForm()}
      {:else}
        <p class={l.role || 'prose'}>
          {#each l.words as w, word (word)}
            {#if doubtful(w, l)}
              <button class="word l{w.level}" class:current={open?.line === line && open?.word === word} onclick={() => choose(line, word)}>{w.t}</button>{' '}
            {:else}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (keyboard users edit the line) -->
              <span class="plain" title={t('திருத்த அழுத்தவும்', 'Click to correct')} onclick={() => choose(line, word)}>{w.t}</span>{' '}
            {/if}
          {/each}
          </p>
        <button class="pen quiet icon" onclick={() => editLine(line)} aria-label={t('இந்த வரியைத் திருத்து', 'Edit this line')} title={t('இந்த வரியைத் திருத்து', 'Edit this line')}><PencilSimple /></button>
      {/if}

      {#if open?.line === line && l.words[open.word]}
        {@const w = l.words[open.word]}
        <div class="decide" transition:slide={reveal}>
          {#if doubtful(w, l)}<ul>{#each w.why as why (why)}<li>{reason(why)}</li>{/each}</ul>{/if}
          <div class="row">
            {#each w.suggest as s (s)}<button onclick={() => decide(w.t.replace(tamil(w.t), () => s))}><ArrowRight />{s}</button>{/each}
            {#if doubtful(w, l)}
              <button class="primary" onclick={() => decide(w.t)}><Check weight="bold" />{t('சரி', 'It is right')}</button>
              {#if tamil(w.t)}<button onclick={everywhere}><CheckCircle />{t('எங்கும் சரி', 'Right everywhere')}</button>{/if}
            {/if}
          </div>
          <form class="row" onsubmit={(e) => { e.preventDefault(); decide(typed) }}>
            <TamilInput bind:value={typed} label={t('சரியான சொல்', 'Correct word')} focus />
            <button>{t('திருத்து', 'Change')}</button>
            <button type="button" onclick={() => decide('')}><Trash />{t('சொல்லை நீக்கு', 'Delete word')}</button>
            {#if open.word > 0}<button type="button" onclick={splitHere} title={t('இந்தச் சொல்லும் பின்னுள்ளவையும் புதிய வரிக்குச் செல்லும்', 'This word and those after it move to a new line')}><Scissors />{t('இங்கிருந்து புதிய வரி', 'New line from here')}</button>{/if}
            <button type="button" class="quiet" onclick={() => (open = null)}><X />{t('மூடு', 'Close')}</button>
          </form>
        </div>
      {/if}

      {#if editing && editing.line === line}
        {#if !editing.add}
          <label class="kind">{t('வரி வகை', 'Kind of line')}
            <select value={l.role || 'prose'} onchange={(e) => send('edit_text', { edit: { kind: 'role', line, role: e.target.value } })}>
              {#each roles() as [value, label] (value)}<option {value}>{label}</option>{/each}
            </select>
          </label>
        {/if}
        {#if editing.add}{@render lineForm()}{:else}
          <button class="add" onclick={() => editLine(line, true)}><Plus />{t('கீழே விடுபட்ட வரியைச் சேர்', 'Add a missing line below')}</button>
        {/if}
      {/if}
    </li>
  {/each}
</ol>

{#if view.accepted.length}
  <details>
    <summary><CaretDown />{t('எங்கும் சரி என்றவை', 'Accepted everywhere')} ({view.accepted.length})</summary>
    <div class="row">
      {#each view.accepted as word (word)}
        <button onclick={() => send('accept_word', { word, accept: false })} title={t('திரும்பப் பெறு', 'Take it back')}>{word}<X /></button>
      {/each}
    </div>
  </details>
{/if}

{/if}

{#snippet lineForm()}
  <form class="row line" onsubmit={saveLine}>
    <TamilInput bind:value={draft} label={editing.add ? t('புதிய வரி', 'New line') : t('வரியின் உரை', 'Line text')} focus />
    <button class="primary">{t('சேமி', 'Save')}</button>
    <button type="button" onclick={() => (editing = null)}>{t('ரத்து', 'Cancel')}</button>
    {#if !editing.add}<small>{t('காலியாகச் சேமித்தால் வரி நீங்கும்.', 'Saving an empty line removes it.')}</small>{/if}
  </form>
{/snippet}

<style>
  .tools { position: sticky; top: 0; z-index: 2; display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); background: var(--panel); padding: var(--s3) 0; border-bottom: 1px solid var(--line); }
  .tabs { display: flex; border: 1px solid var(--line-strong); border-radius: var(--r-md); overflow: hidden; }
  .tabs button { --control: calc(2.75rem - 2px); border: 0; border-radius: 0; background: transparent; }
  .tabs button[aria-selected='true'] { background: var(--tint-strong); }
  ol { list-style: none; margin: var(--s3) 0 0; padding: 0; }
  ol > li { display: grid; grid-template-columns: minmax(0, 1fr) 2rem; column-gap: var(--s2); border-radius: var(--r-sm); padding: 0 var(--s2); scroll-margin-block: 6rem; }
  ol > li > :global(*) { grid-column: 1 / -1; }
  ol > li > p { grid-column: 1; }
  ol > li:hover { background: color-mix(in srgb, var(--tint) 55%, transparent); }
  p { margin: var(--s1) 0; line-height: 2; font-size: 1.05rem; }
  .plain { border-radius: 3px; cursor: text; }
  .plain:hover { background: var(--tint-strong); }
  .word { display: inline; min-height: 0; padding: 0 var(--s1); border: 0; border-bottom: 2px solid; border-radius: 3px; font-weight: 500; font-size: inherit; }
  .word.l1, .word.l1:hover:not(:disabled) { background: var(--doubt1); border-color: var(--doubt1-line); }
  .word.l2, .word.l2:hover:not(:disabled) { background: var(--doubt2); border-color: var(--doubt2-line); }
  .word.l3, .word.l3:hover:not(:disabled) { background: var(--doubt3); border-color: var(--doubt3-line); }
  .word.current { outline: 2px solid var(--accent); outline-offset: 1px; }
  ol > li > .pen { grid-column: 2; grid-row: 1; align-self: start; margin-top: var(--s2); width: 2rem; min-height: 2rem; color: var(--muted); opacity: 0.4; }
  li:hover .pen, .pen:focus-visible { opacity: 1; }
  .decide { display: grid; gap: var(--s3); background: var(--bg); border: 1px solid var(--line-strong); border-radius: var(--r-md); padding: var(--s3); margin: var(--s1) 0 var(--s3); }
  p.verse, p.quote { padding-left: var(--s6); }
  p.heading { font-weight: 700; text-align: center; }
  p.source { text-align: right; }
  p.footnote { font-size: 0.9rem; }
  li.start:not(:first-child) { margin-top: var(--s4); }
  li.furniture p { color: var(--muted); font-size: 0.85rem; }
  .kind { display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); font-size: 0.85rem; font-weight: 600; margin: var(--s1) 0 var(--s3); }
  .decide ul { margin: 0; padding-left: var(--s4); font-size: 0.8rem; color: var(--muted); }
  .row { margin: 0; }
  form.row { align-items: flex-start; }
  .line { margin: var(--s2) 0; }
  .line :global(.typing) { flex-basis: 100%; }
  .line small { flex-basis: 100%; }
  .add { justify-self: start; border-style: dashed; margin-bottom: var(--s2); }
  summary { display: flex; align-items: center; gap: var(--s2); cursor: pointer; margin-top: var(--s5); font-weight: 600; font-size: 0.875rem; list-style: none; }
  details[open] summary :global(svg) { transform: rotate(180deg); }
</style>
