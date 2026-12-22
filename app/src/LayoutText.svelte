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
  import MagicWand from 'phosphor-svelte/lib/MagicWand'
  import Rows from 'phosphor-svelte/lib/Rows'
  import Scissors from 'phosphor-svelte/lib/Scissors'
  import { roles, roleName } from './roles.js'
  import { settings, set, t } from './settings.svelte.js'

  let { view, send, onselect } = $props()

  let chosen = $state([])
  let cutting = $state(false) // the chosen line shows its words, to pick where the new line starts
  let anchor = null
  const left = new Set(['header', 'page_number', 'noise'])
  const apart = (l) => left.has(l.role) || l.role === 'footnote'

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
    cutting = false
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

  const group = (keep, size = 0) => send('edit_text', { edit: { kind: 'group', lines: picked, keep, size } })

  const find = () => send('edit_text', { edit: { kind: 'find', lines: picked } })

  async function split(word) {
    if (await send('edit_text', { edit: { kind: 'split', line: one, word } })) cutting = false
  }

  async function move(up) {
    const line = one
    if (await send('edit_text', { edit: { kind: 'move', line, up } })) chosen = [line + (up ? -1 : 1)]
  }

  async function remove() {
    if (await send('edit_text', { edit: { kind: 'remove', lines: picked } })) chosen = []
  }
</script>

<div class="bar" role="toolbar" aria-label={t('தேர்ந்த வரிகளை அமை', 'Arrange the chosen lines')}>
  <select aria-label={t('தேர்ந்த வரிகளின் வகை', 'Kind of the chosen lines')} disabled={!picked.length} value="" onchange={(e) => { format({ role: e.target.value }); e.target.value = '' }}>
    <option value="" disabled>{picked.length ? `${picked.length} ${t('வரி: வகை', 'lines: kind')}` : t('வரியைத் தேர்ந்தெடுக்கவும்', 'Click a line')}</option>
    {#each roles() as [value, label] (value)}<option {value}>{label}</option>{/each}
  </select>
  <span class="makes">
    <button class="primary" disabled={!picked.length} onclick={() => group(true)} title={t('தேர்ந்த வரிகள் ஒரு பாடல்; வரி முடிவுகள் அப்படியே', 'The chosen lines become one stanza and keep their line endings')}><Rows />{t('பாடல்', 'Stanza')}</button>
    <button disabled={picked.length < 2} onclick={find} title={t('பாடல் எண்கள், இடைவெளிகள் பார்த்துப் பிரிக்கும்', 'Split at the verse numbers or wider gaps on the page')}><MagicWand />{t('பாடல்களைக் கண்டுபிடி', 'Find stanzas')}</button>
    <span class="split">
      <button disabled={picked.length <= settings.stanza} onclick={() => group(true, settings.stanza)} title={t('தேர்ந்த வரிகளைப் பல பாடல்களாகப் பிரி', 'Cut the chosen lines into stanzas of this many')}><Rows />{t('பிரி: ஒவ்வொரு', 'Split every')}</button>
      <select aria-label={t('ஒரு பாடலின் அடிகள்', 'Lines in each stanza')} value={settings.stanza} onchange={(e) => set('stanza', Number(e.currentTarget.value))}>
        {#each [2, 3, 4, 5, 6, 7, 8, 10, 12] as n (n)}<option value={n}>{n}</option>{/each}
      </select>
    </span>
    <button disabled={!picked.length} onclick={() => group(false)} title={t('தேர்ந்த வரிகள் தொடர்ந்து ஓடும் ஒரு பத்தி', 'The chosen lines flow as one paragraph')}><Paragraph />{t('பத்தி', 'Paragraph')}</button>
    <button aria-pressed={cutting} disabled={one === null || view.lines[one].words.length < 2} onclick={() => (cutting = !cutting)} title={t('ஒரு வரியை இரண்டாகப் பிரி', 'Break one line into two')}><Scissors />{t('வரியைப் பிரி', 'Split line')}</button>
    <button disabled={!picked.length} onclick={() => format({ para: false })} title={t('மேலுள்ள பத்தியுடன் இணை', 'Join the chosen lines to the block above')}><ArrowsMerge />{t('மேலே இணை', 'Join above')}</button>
  </span>
  <span class="icons">
    <button class="icon" disabled={!poem} onclick={() => format({ indent: -1 })} title={t('உள்தள்ளலைக் குறை', 'Less indent (verse lines)')} aria-label={t('உள்தள்ளலைக் குறை', 'Less indent')}><TextOutdent /></button>
    <button class="icon" disabled={!poem} onclick={() => format({ indent: 1 })} title={t('உள்தள்ளலைக் கூட்டு', 'More indent (verse lines)')} aria-label={t('உள்தள்ளலைக் கூட்டு', 'More indent')}><TextIndent /></button>
    <button class="icon" disabled={one === null || one === 0} onclick={() => move(true)} title={t('வரியை மேலே நகர்த்து', 'Move line up')} aria-label={t('வரியை மேலே நகர்த்து', 'Move line up')}><ArrowUp /></button>
    <button class="icon" disabled={one === null || one === view.lines.length - 1} onclick={() => move(false)} title={t('வரியைக் கீழே நகர்த்து', 'Move line down')} aria-label={t('வரியைக் கீழே நகர்த்து', 'Move line down')}><ArrowDown /></button>
    <button class="icon" disabled={!picked.length} onclick={remove} title={t('தேர்ந்த வரிகளை நீக்கு (செயல்தவிர் மீட்கும்)', 'Delete chosen lines (Undo brings them back)')} aria-label={t('வரிகளை நீக்கு', 'Delete chosen lines')}><Trash /></button>
  </span>
</div>
<p class="hint">{t('ஒவ்வொரு பெட்டியும் ஒரு பத்தி அல்லது பாடல். Shift+அழுத்தினால் பல வரிகள்.', 'Each box is one paragraph or stanza in the book. Shift+click chooses a range.')}</p>

{#each groups as g (g.lines[0])}
  <section class:left={left.has(g.role)}>
    <header>
      <span>{roleName(g.role)}</span>
      {#if g.carried && !apart(view.lines[g.lines[0]])}<small>{t('முந்தைய பக்கத்தின் தொடர்ச்சி', 'continues from the page before')}</small>{/if}
      {#if left.has(g.role)}<small>{t('நூலில் சேராது', 'left out of the book')}</small>{/if}
    </header>
    <div>
      {#each g.lines as i (i)}
        {@const l = view.lines[i]}
        {#if cutting && one === i}
          <p class="cut" role="group" aria-label={t('புதிய வரி தொடங்கும் சொல்', 'Word that starts the new line')}>
            <small>{t('புதிய வரி எந்தச் சொல்லில் தொடங்க வேண்டும்?', 'Click the word the new line should start with')}</small>
            {#each l.words as w, n (n)}<button disabled={n === 0} onclick={() => split(n)}>{w.t}</button>{/each}
          </p>
        {:else}
          <button class="row-line" aria-pressed={picked.includes(i)} onclick={(e) => choose(i, e)}
            style:padding-left={g.role === 'verse' || g.role === 'quote' ? `${0.75 + Math.max(l.indent - 2, 0) * 0.75}rem` : null}>
            {l.words.map((w) => w.t).join(' ')}
          </button>
        {/if}
      {/each}
    </div>
  </section>
{/each}

<style>
  .bar { position: sticky; top: var(--tools); z-index: 1; display: flex; flex-wrap: wrap; align-items: center; gap: var(--s2); padding: var(--s3) 0; background: var(--panel); border-bottom: 1px solid var(--line); }
  .makes, .icons { display: flex; flex-wrap: wrap; gap: var(--s2); }
  .bar > select { flex-basis: 100%; max-width: none; }
  /* the button and its number read as one control */
  .split { display: flex; }
  .split button { border-radius: var(--r-md) 0 0 var(--r-md); }
  .split select { border-radius: 0 var(--r-md) var(--r-md) 0; margin-left: -1px; }
  .hint { margin: var(--s3) 0; font-size: 0.8rem; color: var(--muted); }
  section { display: grid; grid-template-columns: 7rem minmax(0, 1fr); gap: var(--s3); margin-bottom: var(--s2); }
  header { padding-top: var(--s2); font-size: 0.8rem; font-weight: 600; line-height: 1.4; }
  section > div { border: 1px solid var(--line-strong); border-radius: var(--r-md); padding: var(--s1); }
  .row-line { display: block; width: 100%; min-height: 0; border: 0; border-radius: var(--s1); background: transparent; padding: var(--s1) var(--s3); font-weight: 400; line-height: 1.9; text-align: left; }
  .row-line[aria-pressed='true'] { background: var(--tint-strong); }
  .cut { display: flex; flex-wrap: wrap; gap: var(--s1); margin: 0; padding: var(--s2) var(--s3); background: var(--tint); border-radius: var(--s1); }
  .cut small { flex-basis: 100%; }
  .cut button { min-height: 2rem; padding: 0 var(--s2); font-weight: 400; }
  .cut button:disabled { opacity: 1; border-color: transparent; background: transparent; }
  .makes button[aria-pressed='true'] { background: var(--tint-strong); border-color: var(--accent); }
  .left > div { border-style: dashed; }
  .left, .left .row-line { color: var(--muted); }
</style>
