<script>
  // The same doubtful spelling often appears many times: decide it once.
  import { invoke } from '@tauri-apps/api/core'
  import { flip } from 'svelte/animate'
  import { fade, slide } from 'svelte/transition'
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import Warning from 'phosphor-svelte/lib/Warning'
  import { move, reveal } from './motion.js'
  import TamilInput from './TamilInput.svelte'

  let { onback } = $props()
  let list = $state(null)
  let typed = $state({})
  let asking = $state(null) // { word, to, count } waiting for a yes
  let message = $state('')
  let error = $state('')

  async function refresh() {
    try {
      list = await invoke('list_doubts')
    } catch (e) {
      error = String(e)
    }
  }
  refresh()

  async function settle(word, to) {
    error = ''
    try {
      const changed = await invoke('settle_word', { word, to })
      message = to ? `${word} → ${to}: ${changed} இடங்களில் மாற்றப்பட்டது · places changed. Undo is on each page.` : `${word}: எங்கும் சரி · accepted everywhere.`
      asking = null
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }

  const ask = (d, to) => to?.trim() && (asking = { word: d.word, to: to.trim(), count: d.count })
</script>

<main class="page narrow">
  <button class="quiet rise" onclick={onback}><ArrowLeft /><span>திரும்பு <small>Back</small></span></button>
  <h1 class="rise" style="--i: 1">ஐயச் சொற்கள் <small>Doubtful words in the pages read so far, most repeated first</small></h1>
  <div class="stack">
    <p class="notice rise" style="--i: 2"><Warning />Change a word here only if you are sure it is wrong everywhere. If in doubt, look at it on its page.</p>
    {#if message}<p class="notice good" role="status" transition:slide={reveal}><CheckCircle weight="fill" />{message}</p>{/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    {#if list === null}
      <p class="notice good"><CircleNotch class="spin" />Looking</p>
    {:else if !list.length}
      <p class="notice good"><CheckCircle weight="fill" />ஐயச் சொற்கள் இல்லை · No doubtful words.</p>
    {:else}
      <ul>
        {#each list.slice(0, 200) as d, i (d.word)}
          <li class="tray rise" style="--i: {i + 2}" animate:flip={move} out:fade={reveal}>
            <div class="plate">
              <div class="row">
                <strong>{d.word}</strong>
                <small class="grow">{d.count} இடம் · times, first on page {d.first_page}</small>
                <button onclick={() => settle(d.word, null)}><CheckCircle />எங்கும் சரி · Right everywhere</button>
              </div>
              <form class="row" onsubmit={(e) => { e.preventDefault(); ask(d, typed[d.word]) }}>
                {#each d.suggest as s (s)}<button type="button" onclick={() => ask(d, s)}><ArrowRight />{s}</button>{/each}
                <TamilInput bind:value={() => typed[d.word] ?? '', (v) => (typed[d.word] = v)} label="Correct spelling of {d.word}" placeholder={d.word} />
                <button>எங்கும் மாற்று · Change all</button>
              </form>
              {#if asking?.word === d.word}
                <p class="notice" role="alert" transition:slide={reveal}>
                  <span class="grow">{asking.word} → {asking.to} ({asking.count} இடம் · places)?</span>
                  <button class="primary" onclick={() => settle(asking.word, asking.to)}>ஆம் · Yes, change</button>
                  <button onclick={() => (asking = null)}>இல்லை · No</button>
                </p>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
      {#if list.length > 200}<p>+ {list.length - 200} more</p>{/if}
    {/if}
  </div>
</main>

<style>
  .narrow { max-width: 50rem; }
  h1 { margin: 1rem 0 1.5rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: var(--s3); }
  strong { font-size: 1.2rem; }
  form { margin-top: var(--s3); align-items: flex-start; }
  .plate .notice { margin-top: 0.8rem; }
</style>
