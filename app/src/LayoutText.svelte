<script>
  // How the page's lines sit in the book: which lines make one paragraph or stanza, and what each block is.
  // Each boxed group becomes one paragraph in the Word and PDF files.
  import ArrowDown from 'phosphor-svelte/lib/ArrowDown'
  import ArrowUp from 'phosphor-svelte/lib/ArrowUp'
  import ArrowsMerge from 'phosphor-svelte/lib/ArrowsMerge'
  import Paragraph from 'phosphor-svelte/lib/Paragraph'
  import TextIndent from 'phosphor-svelte/lib/TextIndent'
  import TextOutdent from 'phosphor-svelte/lib/TextOutdent'
  import Trash from 'phosphor-svelte/lib/Trash'
  import { roles } from './roles.js'

  let { view, send, onselect } = $props()

  let chosen = $state([])
  let anchor = null
  const left = new Set(['header', 'page_number', 'noise'])
  const apart = (l) => left.has(l.role) || l.role === 'footnote'
  const name = (role) => roles.find(([v]) => v === (role || 'prose'))?.[1].split(' · ')

  // consecutive lines of one block
  let groups = $derived.by(() => {
    const out = []
    view.lines.forEach((l, i) => {
      const last = out.at(-1)
      const role = l.role || 'prose'
      const joins = last && !view.starts[i] && (apart(l) ? last.role === role : !apart(view.lines[last.lines.at(-1)]))
      if (joins) last.lines.push(i)
      else out.push({ role, lines: [i], carried: i === view.lines.findIndex((x) => !apart(x)) && !view.starts[i] })
    })
    return out
  })

  let picked = $derived(chosen.filter((i) => i < view.lines.length).sort((a, b) => a - b))
  let one = $derived(picked.length === 1 ? picked[0] : null)
  let poem = $derived(picked.length > 0 && picked.every((i) => ['verse', 'quote'].includes(view.lines[i].role)))

  function choose(i, e) {
    if (e.shiftKey && anchor !== null) {
      const [a, b] = [Math.min(anchor, i), Math.max(anchor, i)]
      chosen = Array.from({ length: b - a + 1 }, (_, n) => a + n)
    } else {
      chosen = e.ctrlKey || e.metaKey ? (chosen.includes(i) ? chosen.filter((n) => n !== i) : [...chosen, i]) : chosen.length === 1 && chosen[0] === i ? [] : [i]
      anchor = i
    }
    onselect(i)
  }

  const format = (change) => send('edit_text', { edit: { kind: 'format', lines: picked, role: null, para: null, indent: null, ...change } })

  async function move(up) {
    const line = one
    if (await send('edit_text', { edit: { kind: 'move', line, up } })) chosen = [line + (up ? -1 : 1)]
  }

  async function remove() {
    if (await send('edit_text', { edit: { kind: 'remove', lines: picked } })) chosen = []
  }
</script>

<div class="bar" role="toolbar" aria-label="Arrange the chosen lines">
  <select aria-label="Kind of the chosen lines" disabled={!picked.length} value="" onchange={(e) => { format({ role: e.target.value }); e.target.value = '' }}>
    <option value="" disabled>{picked.length ? `${picked.length} வரி · வகை / Kind` : 'வரியைத் தேர்ந்தெடு · Click a line'}</option>
    {#each roles as [value, label] (value)}<option {value}>{label}</option>{/each}
  </select>
  <button disabled={!picked.length} onclick={() => format({ para: true })} title="Start a new paragraph at the first chosen line"><Paragraph /><span>புதிய பத்தி <small>New paragraph</small></span></button>
  <button disabled={!picked.length} onclick={() => format({ para: false })} title="Join the chosen lines to the paragraph above"><ArrowsMerge /><span>மேலே இணை <small>Join above</small></span></button>
  <span class="icons">
    <button class="icon" disabled={!poem} onclick={() => format({ indent: -1 })} title="Less indent (verse lines)" aria-label="Less indent"><TextOutdent /></button>
    <button class="icon" disabled={!poem} onclick={() => format({ indent: 1 })} title="More indent (verse lines)" aria-label="More indent"><TextIndent /></button>
    <button class="icon" disabled={one === null || one === 0} onclick={() => move(true)} title="Move line up" aria-label="Move line up"><ArrowUp /></button>
    <button class="icon" disabled={one === null || one === view.lines.length - 1} onclick={() => move(false)} title="Move line down" aria-label="Move line down"><ArrowDown /></button>
    <button class="icon" disabled={!picked.length} onclick={remove} title="Delete chosen lines (Undo brings them back)" aria-label="Delete chosen lines"><Trash /></button>
  </span>
</div>
<p class="hint">ஒவ்வொரு பெட்டியும் ஒரு பத்தி · Each box is one paragraph in the book. Shift+click chooses a range.</p>

{#each groups as g (g.lines[0])}
  <section class:left={left.has(g.role)}>
    <header>
      <span>{name(g.role)[0]}<small>{name(g.role)[1]}</small></span>
      {#if g.carried && !apart(view.lines[g.lines[0]])}<small>continues from the page before</small>{/if}
      {#if left.has(g.role)}<small>left out of the book</small>{/if}
    </header>
    <div>
      {#each g.lines as i (i)}
        {@const l = view.lines[i]}
        <button class="row-line" aria-pressed={picked.includes(i)} onclick={(e) => choose(i, e)}
          style:padding-left={g.role === 'verse' || g.role === 'quote' ? `${0.75 + Math.max(l.indent - 2, 0) * 0.75}rem` : null}>
          {l.words.map((w) => w.t).join(' ')}
        </button>
      {/each}
    </div>
  </section>
{/each}

<style>
  .bar { position: sticky; top: var(--tools); z-index: 1; display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); padding: var(--s3) 0; background: var(--panel); border-bottom: 1px solid var(--line); }
  .bar { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; }
  .icons { grid-column: 1 / -1; display: flex; gap: var(--s2); }
  .hint { margin: var(--s3) 0; font-size: 0.8rem; color: var(--muted); }
  section { display: grid; grid-template-columns: 7rem minmax(0, 1fr); gap: var(--s3); margin-bottom: var(--s2); }
  header { padding-top: var(--s2); font-size: 0.8rem; font-weight: 600; line-height: 1.4; }
  section > div { border: 1px solid var(--line-strong); border-radius: var(--r-md); padding: var(--s1); }
  .row-line { display: block; width: 100%; min-height: 0; border: 0; border-radius: var(--s1); background: transparent; padding: var(--s1) var(--s3); font-weight: 400; line-height: 1.9; text-align: left; }
  .row-line[aria-pressed='true'] { background: var(--tint-strong); }
  .left > div { border-style: dashed; }
  .left, .left .row-line { color: var(--muted); }
</style>
