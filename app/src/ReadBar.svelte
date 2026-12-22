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
  import { reading, readPages, stopReading, local, chooseReader } from './reading.svelte.js'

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
      பக்கங்கள் படிக்கப்படுகின்றன · Reading the pages:
      {#if reading.progress}{reading.progress.done + 1} / {reading.progress.total} (page {reading.progress.page}, {reading.progress.step}){:else}starting{/if}
      {#if reading.progress}<Meter value={reading.progress.done} max={reading.progress.total} label="Pages read" />{/if}
      <small>Stopping is safe. What is already read is kept and not charged again.</small>
    </span>
    <button onclick={stopReading}><Stop weight="fill" />நிறுத்து · Stop</button>
  </div>
{:else if plan?.to_read}
  <div class="notice good bar" transition:slide={reveal}>
    <Scan />
    <span class="grow">{plan.to_read} பக்கங்கள் இன்னும் படிக்கப்படவில்லை · {plan.to_read} pages not read yet</span>
    {#if plan.to_pay > 0 && !hasKey}
      <button onclick={() => (adding = !adding)} aria-expanded={adding}><Key />சாவியைச் சேர் · Add your Sarvam key</button>
    {/if}
    <label class="reader">
      <span>இந்தக் கணினியில் · On this computer</span>
      <select value={local.reader} onchange={(e) => chooseReader(e.currentTarget.value)}>
        <option value="paddle">PaddleOCR</option>
        <option value="tesseract">Tesseract</option>
        <option value="both">Both (recommended)</option>
      </select>
    </label>
    <button class="primary" onclick={() => readPages(first, last)} disabled={plan.to_pay > 0 && !hasKey}>
      <Play weight="fill" />படி · Read them {plan.to_pay ? `(about ₹${plan.rupees.toFixed(2)} + GST to Sarvam)` : '(no charge)'}
    </button>
    {#if adding && plan.to_pay > 0 && !hasKey}<div class="form" transition:slide={reveal}><KeyForm onsaved={refresh} /></div>{/if}
  </div>
{/if}
{#if reading.error}<p class="error bar" role="alert"><Warning />{reading.error}</p>{/if}

<style>
  .bar { margin: 0; border-radius: 0; border-bottom: 1px solid var(--line); }
  .reader { display: flex; align-items: center; gap: var(--s2); font-weight: 600; font-size: 0.8rem; }
  .form { flex-basis: 100%; max-width: 40rem; max-height: 45vh; overflow: auto; }
</style>
