<script>
  // "These pages have not been read yet": what it costs, a button, progress and stop.
  import { invoke } from '@tauri-apps/api/core'
  import { slide } from 'svelte/transition'
  import Key from 'phosphor-svelte/lib/Key'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import Play from 'phosphor-svelte/lib/Play'
  import Scan from 'phosphor-svelte/lib/Scan'
  import Stop from 'phosphor-svelte/lib/Stop'
  import Warning from 'phosphor-svelte/lib/Warning'
  import Meter from './Meter.svelte'
  import { reveal } from './motion.js'
  import KeyForm from './KeyForm.svelte'
  import { reading, readPages, stopReading } from './reading.svelte.js'
  import { t } from './settings.svelte.js'

  let { first, last } = $props()
  let plan = $state(null)
  let hasKey = $state(false)
  let adding = $state(false) // the key form is open

  function refresh() {
    invoke('ocr_plan', { first, last }).then((p) => (plan = p))
    invoke('has_key').then((h) => (hasKey = h))
  }
  $effect(() => {
    reading.finished
    refresh()
  })
</script>

{#if reading.running}
  <div class="notice good bar" role="status" transition:slide={reveal}>
    <CircleNotch class="spin" />
    <span class="grow">
      {t('பக்கங்கள் படிக்கப்படுகின்றன:', 'Reading the pages:')}
      {#if reading.progress}{reading.progress.done + 1} / {reading.progress.total} ({t('பக்கம்', 'page')} {reading.progress.page}){:else}…{/if}
      {#if reading.progress}<Meter value={reading.progress.done} max={reading.progress.total} label="Pages read" />{/if}
      <small>{t('நிறுத்தலாம்; படித்தவை அப்படியே இருக்கும், மீண்டும் கட்டணம் இல்லை.', 'Stopping is safe. What is already read is kept and not charged again.')}</small>
    </span>
    <button onclick={stopReading}><Stop weight="fill" />{t('நிறுத்து', 'Stop')}</button>
  </div>
{:else if plan?.to_read}
  <div class="notice good bar" transition:slide={reveal}>
    <Scan />
    <span class="grow">{plan.to_read} {t('பக்கங்கள் இன்னும் படிக்கப்படவில்லை', 'pages not read yet')}</span>
    {#if plan.to_pay > 0 && !hasKey}
      <button onclick={() => (adding = !adding)} aria-expanded={adding}><Key />{t('Sarvam சாவியைச் சேர்', 'Add your Sarvam key')}</button>
    {/if}
    <button class="primary" onclick={() => readPages(first, last)} disabled={plan.to_pay > 0 && !hasKey}>
      <Play weight="fill" />{t('படி', 'Read them')} {plan.to_pay ? `(₹${plan.rupees.toFixed(2)} + GST, Sarvam)` : t('(கட்டணம் இல்லை)', '(no charge)')}
    </button>
    {#if adding && plan.to_pay > 0 && !hasKey}<div class="form" transition:slide={reveal}><KeyForm onsaved={refresh} /></div>{/if}
  </div>
{/if}
{#if reading.error}<p class="error bar" role="alert"><Warning />{reading.error}</p>{/if}

<style>
  .bar { margin: 0; border-radius: 0; border-bottom: 1px solid var(--line); }
  .form { flex-basis: 100%; max-width: 40rem; max-height: 45vh; overflow: auto; }
</style>
