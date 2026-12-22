<script>
  import { invoke } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'
  import { slide } from 'svelte/transition'
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import Books from 'phosphor-svelte/lib/Books'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import FilePdf from 'phosphor-svelte/lib/FilePdf'
  import FolderSimple from 'phosphor-svelte/lib/FolderSimple'
  import Scan from 'phosphor-svelte/lib/Scan'
  import TextAa from 'phosphor-svelte/lib/TextAa'
  import UploadSimple from 'phosphor-svelte/lib/UploadSimple'
  import Warning from 'phosphor-svelte/lib/Warning'
  import X from 'phosphor-svelte/lib/X'
  import { reveal } from './motion.js'

  let { oncreated, oncancel } = $props()

  let kind = $state('scan') // scan: the app reads the PDF; text: they bring their own
  let source = $state('')
  let textFile = $state('')
  let pasted = $state('')
  let name = $state('')
  let location = $state('')
  let size = $state(10)
  let busy = $state(false)
  let error = $state('')

  invoke('default_location')
    .then((l) => (location ||= l))
    .catch((e) => (error = String(e)))

  async function choosePdf() {
    const path = await open({ filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    if (!path) return
    source = path
    name ||= path.split(/[\\/]/).pop().replace(/\.pdf$/i, '')
  }

  async function chooseText() {
    const path = await open({ filters: [{ name: 'Word or text', extensions: ['docx', 'txt'] }] })
    if (!path) return
    textFile = path
    name ||= path.split(/[\\/]/).pop().replace(/\.(docx|txt)$/i, '')
  }

  let ready = $derived(name.trim() && location && (kind === 'scan' ? source : textFile || pasted.trim()))

  async function chooseLocation() {
    const path = await open({ directory: true })
    if (path) location = path
  }

  async function create(e) {
    e.preventDefault()
    error = ''
    busy = true
    try {
      const given = kind === 'text'
      oncreated(
        await invoke('create_project', {
          parent: location,
          name,
          source: source || null,
          partSize: size,
          text: given && !textFile ? pasted : null,
          textFile: given && textFile ? textFile : null,
        }),
      )
    } catch (err) {
      error = String(err)
    }
    busy = false
  }
</script>

<main class="page narrow">
  <button class="quiet rise" type="button" onclick={oncancel} disabled={busy}><ArrowLeft /><span>ரத்து <small>Cancel</small></span></button>
  <h1 class="rise" style="--i: 1">புதிய திட்டம் <small>New project</small></h1>

  <form onsubmit={create} class="stack">
    <fieldset class="choices rise" style="--i: 2">
      <legend>எப்படித் தொடங்குவது? <small>How do you want to start?</small></legend>
      {#each [['scan', Scan, 'PDF-ஐப் படி', 'Read my PDF', 'The app reads the pages. Needs a Sarvam key.'], ['text', TextAa, 'என்னிடம் உரை உள்ளது', 'I already have the text', 'From Google Docs or Word. Free.']] as [value, Icon, tamil, english, more] (value)}
        <button type="button" class="choice" class:chosen={kind === value} aria-pressed={kind === value} onclick={() => (kind = value)}>
          <span class="badge"><Icon /></span>
          <span class="grow">{tamil}<small>{english}</small><small>{more}</small></span>
          <span class="tick"><CheckCircle weight="fill" /></span>
        </button>
      {/each}
    </fieldset>

    {#if kind === 'text'}
      <section class="tray" transition:slide={reveal}>
        <div class="plate stack">
          <h2>உரை <small>Your text: a Word or text file, or paste it below</small></h2>
          <div><button type="button" onclick={chooseText}><UploadSimple /><span>கோப்பைத் தேர்ந்தெடு <small>Choose a .docx or .txt file</small></span></button></div>
          {#if textFile}
            <p class="row path"><span class="grow">{textFile}</span><button type="button" class="icon quiet" onclick={() => (textFile = '')} aria-label="Remove this file"><X /></button></p>
          {:else}
            <textarea bind:value={pasted} rows="6" aria-label="Paste the text here" placeholder="இங்கே ஒட்டவும் · Paste here"></textarea>
          {/if}
        </div>
      </section>
    {/if}

    <section class="tray rise" style="--i: 3">
      <div class="plate stack">
        <div class="head"><span class="badge"><FilePdf /></span><h2>புத்தகம் <small>{kind === 'scan' ? 'The book (PDF)' : 'The scanned PDF, if you have it (recommended: you can then compare with the page)'}</small></h2></div>
        <div><button type="button" onclick={choosePdf}><UploadSimple /><span>PDF-ஐத் தேர்ந்தெடு <small>Choose the PDF</small></span></button></div>
        {#if source}<p class="path">{source}</p>{/if}
        <label class="stack name">பெயர் <small>Project name</small><input type="text" bind:value={name} maxlength="80" aria-label="Project name" /></label>
      </div>
    </section>

    <section class="tray rise" style="--i: 4">
      <div class="plate stack">
        <div class="head"><span class="badge"><Books /></span><h2>ஒரு பகுதியில் எத்தனை பக்கங்கள்? <small>Pages in one part. You can change this later without losing work.</small></h2></div>
        <div class="segments" role="group" aria-label="Pages in one part">
          {#each [5, 10, 20, 50] as n (n)}
            <button type="button" class:on={size === n} aria-pressed={size === n} onclick={() => (size = n)}>{n}</button>
          {/each}
          <i style="transform: translateX({[5, 10, 20, 50].indexOf(size) * 100}%)"></i>
        </div>
        <div class="head keep"><span class="badge"><FolderSimple /></span><h2>எங்கே சேமிக்க வேண்டும்? <small>Where to keep it. A new folder with the project's name is made here.</small></h2></div>
        <div class="row"><p class="path grow">{location}</p><button type="button" onclick={chooseLocation}>மாற்று <small>Change</small></button></div>
      </div>
    </section>

    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    <div class="row centre">
      <button class="primary big go" disabled={busy || !ready}>
        <span>{busy ? 'உருவாக்கப்படுகிறது…' : 'திட்டத்தை உருவாக்கு'} <small>{busy ? 'Creating' : 'Create project'}</small></span>
        <span class="orb">{#if busy}<CircleNotch class="spin" />{:else}<ArrowRight />{/if}</span>
      </button>
    </div>
  </form>
</main>

<style>
  .narrow { max-width: 46rem; }
  h1 { margin: 1rem 0 1.8rem; }
  .choices { border: 0; margin: 0; padding: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 0.9rem; }
  legend { margin-bottom: 0.7rem; font-weight: 700; padding: 0; }
  .choice { align-items: flex-start; gap: 0.9rem; border-radius: var(--r-lg); padding: 1.2rem; }
  .choice .tick { color: var(--accent); font-size: 1.4rem; opacity: 0; transform: scale(0.4); transition: opacity 0.35s var(--ease), transform 0.45s var(--ease); }
  .choice.chosen .tick { opacity: 1; transform: none; }
  .name { gap: 0.3rem; font-weight: 700; }
  .head { margin: 0; }
  .keep { margin-top: 0.6rem; }
  .segments { position: relative; display: grid; grid-template-columns: repeat(4, 1fr); background: var(--shell); border-radius: 999px; padding: 0.3rem; max-width: 22rem; }
  .segments button { position: relative; z-index: 1; background: transparent; border: 0; }
  .segments button.on { color: var(--on-accent); }
  .segments i { position: absolute; top: 0.3rem; bottom: 0.3rem; left: 0.3rem; width: calc((100% - 0.6rem) / 4); border-radius: 999px; background: var(--accent); transition: transform 0.5s var(--ease); }
  @media (max-width: 640px) { .choices { grid-template-columns: 1fr; } }
</style>
