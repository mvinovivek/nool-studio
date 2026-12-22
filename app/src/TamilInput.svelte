<script>
  // A text box where "amma" types as அம்மா. Space, Enter or leaving the box takes the likeliest word;
  // Backspace straight after gives the spelling exactly as typed. A Tamil keyboard passes through untouched.
  import { invoke } from '@tauri-apps/api/core'
  import { toTamil } from './translit.js'
  import { typing, setTamil } from './typing.svelte.js'

  let { value = $bindable(''), label, placeholder = '', focus = false } = $props()
  let box
  let latin = '' // the English letters of the word being typed
  let start = 0
  let shown = $state('') // that word as it stands in the box
  let choices = $state([])
  let taken = null // { start, typed, word, caret } of the last word swapped in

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
    choices = []
    if (next) lookup(next).then((list) => shown === next && (choices = list))
  }

  function forget() {
    latin = shown = ''
    choices = []
  }

  // swap the finished word for `word`, keeping the cursor where it was relative to what follows
  function take(word, from = start, typed = shown) {
    if (!word || word === typed || box.value.slice(from, from + typed.length) !== typed) return
    const after = box.selectionStart - (from + typed.length)
    put(from, from + typed.length, word)
    box.selectionStart = box.selectionEnd = from + word.length + Math.max(after, 0)
    taken = { start: from, typed, word, caret: box.selectionStart }
  }

  function commit() {
    if (!shown) return
    const [from, typed, list] = [start, shown, choices]
    forget()
    if (list.length) take(list[0], from, typed)
    else lookup(typed).then((late) => take(late[0], from, typed))
  }

  function beforeinput(e) {
    if (!typing.tamil) return
    const at = box.selectionStart
    const here = shown && at === start + shown.length && at === box.selectionEnd
    if (e.inputType === 'insertText' && /^[a-zA-Z]$/.test(e.data ?? '')) {
      e.preventDefault()
      if (!here) {
        commit()
        forget()
        start = box.selectionStart
        if (box.selectionEnd > start) put(start, box.selectionEnd, '')
      }
      taken = null
      latin += e.data
      show()
    } else if (e.inputType === 'deleteContentBackward' && here) {
      e.preventDefault()
      latin = latin.slice(0, -1)
      show()
    } else if (e.inputType === 'deleteContentBackward' && taken && (at === taken.caret || at === taken.caret + 1)) {
      e.preventDefault()
      const { start: from, typed, word } = taken
      taken = null
      put(from, from + word.length, typed)
    } else if (e.inputType === 'insertText') {
      // a space or a mark ends the word; the choice is made before it goes in
      commit()
      if (e.data !== ' ') taken = null
    } else forget()
  }

  function keydown(e) {
    if (e.key === 'Enter' && shown) {
      e.preventDefault() // the first Enter settles the word, the next one saves
      commit()
    } else if (/^(Arrow|Home|End|Escape|Tab)/.test(e.key)) commit()
  }

  function pick(word) {
    const [from, typed] = [start, shown]
    forget()
    take(word, from, typed)
    taken = null
    box.focus()
  }

  $effect(() => {
    if (focus) box.focus()
  })
</script>

<span class="typing">
  <span class="line">
    <input bind:this={box} type="text" bind:value {placeholder} aria-label={label} lang="ta" spellcheck="false" autocomplete="off"
      onbeforeinput={beforeinput} onkeydown={keydown} onpointerdown={commit} onblur={commit} />
    <button type="button" class="mode" aria-pressed={typing.tamil} title="Ctrl+Space: type in Tamil or English"
      onpointerdown={(e) => e.preventDefault()} onclick={() => { commit(); setTamil(!typing.tamil); box.focus() }}>{typing.tamil ? 'அ' : 'A'}</button>
  </span>
  {#if shown && choices.length}
    <span class="choices" role="group" aria-label="Words that sound like this">
      {#each [...choices, ...(choices.includes(shown) ? [] : [shown])] as word, i (word)}
        <button type="button" class:first={i === 0} onpointerdown={(e) => e.preventDefault()} onclick={() => pick(word)}>{word}</button>
      {/each}
    </span>
  {/if}
</span>

<svelte:window onkeydown={(e) => { if (e.ctrlKey && e.code === 'Space' && document.activeElement === box) { e.preventDefault(); commit(); setTamil(!typing.tamil) } }} />

<style>
  .typing { flex: 1; min-width: 12rem; display: grid; gap: 0.35rem; }
  .line { display: flex; gap: 0.35rem; }
  input { flex: 1; min-width: 0; }
  .mode { min-width: 2.6rem; padding: 0.2rem 0.5rem; font-weight: 700; }
  .choices { display: flex; flex-wrap: wrap; gap: 0.3rem; }
  .choices button { min-height: 2rem; padding: 0.15rem 0.7rem; font-size: 0.95rem; }
  .choices .first { border-color: var(--accent); font-weight: 700; }
</style>
