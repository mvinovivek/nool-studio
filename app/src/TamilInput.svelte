<script>
  // A text box that types Tamil from English letters, with a list of choices like Google's typing tool.
  // The list always holds the exact spelling and the English letters, so any word can be typed, known or not.
  // Up/Down or 1-9 choose; Space or Enter takes the choice; Esc keeps the English. A Tamil keyboard passes through.
  import { invoke } from '@tauri-apps/api/core'
  import Keyboard from 'phosphor-svelte/lib/Keyboard'
  import { toTamil } from './translit.js'
  import { t } from './settings.svelte.js'
  import { typing, setTamil, preferred, prefer } from './typing.svelte.js'

  let { value = $bindable(''), label, placeholder = '', focus = false } = $props()
  let box
  let latin = $state('') // the English letters of the word being typed
  let start = 0
  let shown = $state('') // that word as it stands in the box
  let known = $state([]) // words from the word list that sound like it
  let at = $state(0) // the highlighted choice
  let taken = null // { start, typed, word, caret } of the last word swapped in

  let choices = $derived.by(() => {
    if (!shown) return []
    const list = known.slice(0, 5).map((text) => ({ text, note: '' }))
    const spelled = list.find((c) => c.text === shown)
    const asTyped = t('அப்படியே', 'as typed')
    if (spelled) spelled.note = asTyped
    else list.push({ text: shown, note: asTyped })
    list.push({ text: latin, note: 'English' })
    // letters that spell one thing on purpose (n-, _, N L R inside a word): that spelling leads
    const meant = /n-|_|.[NLR]/.test(latin)
    const mine = list.findIndex((c) => c.text === (preferred(latin) ?? (meant ? shown : null)))
    if (mine > 0) list.unshift(...list.splice(mine, 1))
    return list
  })

  const lookup = (word) => invoke('tamil_words', { word }).catch(() => [])
  lookup('') // loads the word list before it is needed

  function put(from, to, text) {
    box.setRangeText(text, from, to, 'end')
    value = box.value
    box.dispatchEvent(new Event('input', { bubbles: true }))
  }

  function show() {
    const next = toTamil(latin)
    put(start, start + shown.length, next)
    shown = next
    known = []
    at = 0
    if (next) lookup(next).then((list) => shown === next && (known = list))
  }

  function forget() {
    latin = shown = ''
    known = []
    at = 0
  }

  // swap the finished word for `word`, keeping the cursor where it was relative to what follows
  function swap(from, typed, word) {
    if (!word || word === typed || box.value.slice(from, from + typed.length) !== typed) return
    const after = box.selectionStart - (from + typed.length)
    put(from, from + typed.length, word)
    box.selectionStart = box.selectionEnd = from + word.length + Math.max(after, 0)
    taken = { start: from, typed, word, caret: box.selectionStart }
  }

  // end the word with the highlighted choice
  function commit() {
    if (!shown) return
    const [from, typed, letters, ready, word] = [start, shown, latin, known.length, choices[at]?.text]
    const moved = at > 0
    const chose = moved || /n-|_|.[NLR]/.test(latin)
    forget()
    if (moved) prefer(letters, word)
    if (ready || chose) swap(from, typed, word)
    else lookup(typed).then((late) => swap(from, typed, preferred(letters) ?? late[0]))
  }

  function pick(i) {
    at = i
    const [letters, word] = [latin, choices[i].text]
    prefer(letters, i === 0 ? null : word)
    swap(start, shown, word)
    forget()
    taken = null
    box.focus()
  }

  function beforeinput(e) {
    if (!typing.tamil) return
    const cursor = box.selectionStart
    const here = shown && cursor === start + shown.length && cursor === box.selectionEnd
    const c = e.inputType === 'insertText' ? (e.data ?? '') : ''
    if (/^[a-zA-Z]$/.test(c) || (here && (c === '_' || (c === '-' && latin.endsWith('n'))))) {
      e.preventDefault()
      if (!here) {
        commit()
        forget()
        start = box.selectionStart
        if (box.selectionEnd > start) put(start, box.selectionEnd, '')
      }
      taken = null
      latin += c
      show()
    } else if (here && /^[1-9]$/.test(c) && choices[c - 1]) {
      e.preventDefault()
      pick(c - 1)
    } else if (e.inputType === 'deleteContentBackward' && here) {
      e.preventDefault()
      latin = latin.slice(0, -1)
      show()
    } else if (e.inputType === 'deleteContentBackward' && taken && (cursor === taken.caret || cursor === taken.caret + 1)) {
      // straight after a swap, Backspace gives the spelling as typed
      e.preventDefault()
      const { start: from, typed, word } = taken
      taken = null
      put(from, from + word.length, typed)
    } else if (e.inputType === 'insertText') {
      // a space or a mark ends the word; the choice is made before it goes in
      commit()
      if (c !== ' ') taken = null
    } else forget()
  }

  function keydown(e) {
    if (e.ctrlKey && e.code === 'Space') {
      e.preventDefault()
      commit()
      setTamil(!typing.tamil)
    } else if (!shown) return
    else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      at = (at + (e.key === 'ArrowDown' ? 1 : choices.length - 1)) % choices.length
    } else if (e.key === 'Enter') {
      e.preventDefault() // the first Enter settles the word, the next one saves
      commit()
    } else if (e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      swap(start, shown, latin)
      forget()
      taken = null
    } else if (/^(Arrow|Home|End|Tab)/.test(e.key)) commit()
  }

  $effect(() => {
    if (focus) box.focus()
  })
</script>

<span class="typing">
  <span class="line">
    <input bind:this={box} type="text" bind:value {placeholder} aria-label={label} lang="ta" spellcheck="false" autocomplete="off"
      onbeforeinput={beforeinput} onkeydown={keydown} onpointerdown={commit} onblur={commit} />
    <button type="button" class="mode" aria-pressed={typing.tamil} aria-label={t('தமிழ்த் தட்டச்சு', 'Tamil typing')}
      title={typing.tamil ? t('தமிழ்த் தட்டச்சு இயக்கத்தில் (Ctrl+Space)', 'Typing in Tamil (Ctrl+Space)') : t('ஆங்கிலத் தட்டச்சு (Ctrl+Space)', 'Typing in English (Ctrl+Space)')}
      onpointerdown={(e) => e.preventDefault()} onclick={() => { commit(); setTamil(!typing.tamil); box.focus() }}><Keyboard weight={typing.tamil ? 'fill' : 'regular'} /></button>
  </span>
  {#if choices.length}
    <span class="choices" role="listbox" aria-label={`${t('தேர்வுகள்', 'Choices for')} ${latin}`}>
      {#each choices as c, i (i)}
        <button type="button" role="option" aria-selected={i === at} onpointerdown={(e) => e.preventDefault()} onclick={() => pick(i)}>
          <kbd>{i + 1}</kbd><span>{c.text}</span><em>{c.note}</em>
        </button>
      {/each}
    </span>
  {/if}
</span>

<style>
  .typing { position: relative; flex: 1; min-width: 14rem; display: block; }
  .line { display: flex; gap: var(--s2); }
  input { flex: 1; min-width: 0; }
  .mode { width: var(--control); padding: 0; flex: none; }
  .mode[aria-pressed='true'] { background: var(--tint-strong); border-color: var(--accent); color: var(--accent); }
  .mode :global(svg) { font-size: 1.25rem; }
  .choices { position: absolute; z-index: 5; top: calc(100% + var(--s1)); left: 0; width: 17rem; display: grid; padding: var(--s1); background: var(--panel); border: 1px solid var(--line-strong); border-radius: var(--r-md); box-shadow: var(--float); }
  .choices button { display: grid; grid-template-columns: 1.5rem minmax(0, 1fr) auto; align-items: center; gap: var(--s2); min-height: 2rem; padding: 0 var(--s2); border: 0; background: transparent; font-weight: 500; text-align: left; justify-content: stretch; }
  .choices button[aria-selected='true'] { background: var(--tint-strong); }
  kbd { font: inherit; font-size: 0.75rem; color: var(--muted); }
  em { font-style: normal; font-size: 0.75rem; color: var(--muted); }
</style>
