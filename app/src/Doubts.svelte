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
  import { t } from './settings.svelte.js'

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
      message = to ? `${word} → ${to}: ${changed} ${t('இடங்களில் மாற்றப்பட்டது. ஒவ்வொரு பக்கத்திலும் செயல்தவிர்க்கலாம்.', 'places changed. Undo is on each page.')}` : `${word}: ${t('எங்கும் சரி', 'accepted everywhere')}`
      asking = null
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }

  const ask = (d, to) => to?.trim() && (asking = { word: d.word, to: to.trim(), count: d.count })
</script>

<main class="page narrow">
  <button class="quiet rise" onclick={onback}><ArrowLeft />{t('திரும்பு', 'Back')}</button>
  <h1 class="rise" style="--i: 1">{t('ஐயச் சொற்கள்', 'Doubtful words')}<small>{t('படித்த பக்கங்களில்; அதிகம் வருபவை முதலில்', 'In the pages read so far, most repeated first')}</small></h1>
  <div class="stack">
    <p class="notice rise" style="--i: 2"><Warning />{t('எல்லா இடத்திலும் தவறு என்று உறுதியானால் மட்டும் இங்கே மாற்றவும். ஐயம் இருந்தால் பக்கத்தில் பார்க்கவும்.', 'Change a word here only if you are sure it is wrong everywhere. If in doubt, look at it on its page.')}</p>
    {#if message}<p class="notice good" role="status" transition:slide={reveal}><CheckCircle weight="fill" />{message}</p>{/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    {#if list === null}
      <p class="notice good"><CircleNotch class="spin" />{t('தேடுகிறது…', 'Looking…')}</p>
    {:else if !list.length}
      <p class="notice good"><CheckCircle weight="fill" />{t('ஐயச் சொற்கள் இல்லை', 'No doubtful words.')}</p>
    {:else}
      <ul>
        {#each list.slice(0, 200) as d, i (d.word)}
          <li class="tray rise" style="--i: {i + 2}" animate:flip={move} out:fade={reveal}>
            <div class="plate">
              <div class="row">
                <strong>{d.word}</strong>
                <small class="grow">{d.count} {t('இடம்; முதலில் பக்கம்', 'times, first on page')} {d.first_page}</small>
                <button onclick={() => settle(d.word, null)}><CheckCircle />{t('எங்கும் சரி', 'Right everywhere')}</button>
              </div>
              <form class="row" onsubmit={(e) => { e.preventDefault(); ask(d, typed[d.word]) }}>
                {#each d.suggest as s (s)}<button type="button" onclick={() => ask(d, s)}><ArrowRight />{s}</button>{/each}
                <TamilInput bind:value={() => typed[d.word] ?? '', (v) => (typed[d.word] = v)} label={`${t('சரியான எழுத்து', 'Correct spelling of')} ${d.word}`} placeholder={d.word} />
                <button>{t('எங்கும் மாற்று', 'Change all')}</button>
              </form>
              {#if asking?.word === d.word}
                <p class="notice" role="alert" transition:slide={reveal}>
                  <span class="grow">{asking.word} → {asking.to} ({asking.count} {t('இடம்', 'places')})?</span>
                  <button class="primary" onclick={() => settle(asking.word, asking.to)}>{t('ஆம், மாற்று', 'Yes, change')}</button>
                  <button onclick={() => (asking = null)}>{t('இல்லை', 'No')}</button>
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
