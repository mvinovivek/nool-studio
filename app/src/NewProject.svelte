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
  import { t } from './settings.svelte.js'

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
    const path = await open({ filters: [{ name: t('Word அல்லது உரை', 'Word or text'), extensions: ['docx', 'txt'] }] })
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
  <button class="quiet rise" type="button" onclick={oncancel} disabled={busy}><ArrowLeft />{t('ரத்து', 'Cancel')}</button>
  <h1 class="rise" style="--i: 1">{t('புதிய திட்டம்', 'New project')}</h1>

  <form onsubmit={create} class="stack">
    <fieldset class="choices rise" style="--i: 2">
      <legend>{t('எப்படித் தொடங்குவது?', 'How do you want to start?')}</legend>
      {#each [['scan', Scan, t('PDF-ஐப் படி', 'Read my PDF'), t('செயலி பக்கங்களைப் படிக்கும். Sarvam சாவி தேவை.', 'The app reads the pages. Needs a Sarvam key.')], ['text', TextAa, t('என்னிடம் உரை உள்ளது', 'I already have the text'), t('Google Docs அல்லது Word-இலிருந்து. இலவசம்.', 'From Google Docs or Word. Free.')]] as [value, Icon, title, more] (value)}
        <button type="button" class="choice" class:chosen={kind === value} aria-pressed={kind === value} onclick={() => (kind = value)}>
          <span class="badge"><Icon /></span>
          <span class="grow">{title}<small>{more}</small></span>
          <span class="tick"><CheckCircle weight="fill" /></span>
        </button>
      {/each}
    </fieldset>

    {#if kind === 'text'}
      <section class="tray" transition:slide={reveal}>
        <div class="plate stack">
          <h2>{t('உங்கள் உரை', 'Your text')}<small>{t('Word அல்லது உரைக் கோப்பு, அல்லது கீழே ஒட்டவும்', 'A Word or text file, or paste it below')}</small></h2>
          <div><button type="button" onclick={chooseText}><UploadSimple />{t('.docx அல்லது .txt கோப்பைத் தேர்ந்தெடு', 'Choose a .docx or .txt file')}</button></div>
          {#if textFile}
            <p class="row path"><span class="grow">{textFile}</span><button type="button" class="icon quiet" onclick={() => (textFile = '')} aria-label="Remove this file"><X /></button></p>
          {:else}
            <textarea bind:value={pasted} rows="6" aria-label="Paste the text here" placeholder={t('இங்கே ஒட்டவும்', 'Paste here')}></textarea>
          {/if}
        </div>
      </section>
    {/if}

    <section class="tray rise" style="--i: 3">
      <div class="plate stack">
        <div class="head"><span class="badge"><FilePdf /></span><h2>{t('புத்தகம் (PDF)', 'The book (PDF)')}{#if kind !== 'scan'}<small>{t('ஸ்கேன் PDF இருந்தால் சேர்க்கவும்; பக்கத்துடன் ஒப்பிடலாம்', 'The scanned PDF, if you have it: you can then compare with the page')}</small>{/if}</h2></div>
        <div><button type="button" onclick={choosePdf}><UploadSimple />{t('PDF-ஐத் தேர்ந்தெடு', 'Choose the PDF')}</button></div>
        {#if source}<p class="path">{source}</p>{/if}
        <label class="stack name">{t('திட்டத்தின் பெயர்', 'Project name')}<input type="text" bind:value={name} maxlength="80" aria-label="Project name" /></label>
      </div>
    </section>

    <section class="tray rise" style="--i: 4">
      <div class="plate stack">
        <div class="head"><span class="badge"><Books /></span><h2>{t('ஒரு பகுதியில் எத்தனை பக்கங்கள்?', 'Pages in one part')}<small>{t('பின்னர் மாற்றலாம்; வேலை இழக்காது.', 'You can change this later without losing work.')}</small></h2></div>
        <div class="segments" role="group" aria-label="Pages in one part">
          {#each [5, 10, 20, 50] as n (n)}
            <button type="button" class:on={size === n} aria-pressed={size === n} onclick={() => (size = n)}>{n}</button>
          {/each}
        </div>
        <div class="head keep"><span class="badge"><FolderSimple /></span><h2>{t('எங்கே சேமிக்க வேண்டும்?', 'Where to keep it')}<small>{t('திட்டத்தின் பெயரில் இங்கே ஒரு கோப்புறை உருவாகும்.', "A new folder with the project's name is made here.")}</small></h2></div>
        <div class="row"><p class="path grow">{location}</p><button type="button" onclick={chooseLocation}>{t('மாற்று', 'Change')}</button></div>
      </div>
    </section>

    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    <div class="row centre">
      <button class="primary big go" disabled={busy || !ready}>
        <span>{busy ? t('உருவாக்கப்படுகிறது…', 'Creating…') : t('திட்டத்தை உருவாக்கு', 'Create project')}</span>
        <span class="orb">{#if busy}<CircleNotch class="spin" />{:else}<ArrowRight />{/if}</span>
      </button>
    </div>
  </form>
</main>

<style>
  .narrow { max-width: 44rem; }
  h1 { margin: var(--s3) 0 var(--s5); }
  .choices { border: 0; margin: 0; padding: 0; display: grid; grid-template-columns: 1fr 1fr; gap: var(--s3); }
  legend { margin-bottom: var(--s3); font-weight: 700; padding: 0; }
  .choice { justify-content: flex-start; align-items: flex-start; gap: var(--s3); padding: var(--s4); }
  .choice .tick { color: var(--accent); font-size: 1.25rem; opacity: 0; }
  .choice.chosen .tick { opacity: 1; }
  .name { gap: var(--s1); font-weight: 700; }
  .head { margin: 0; }
  .keep { margin-top: var(--s2); }
  .segments { display: grid; grid-template-columns: repeat(4, 1fr); max-width: 20rem; border: 1px solid var(--line-strong); border-radius: var(--r-md); overflow: hidden; }
  .segments button { --control: calc(2.75rem - 2px); border: 0; border-radius: 0; background: transparent; }
  .segments button.on, .segments button.on:hover:not(:disabled) { background: var(--accent); color: var(--on-accent); }
  @media (max-width: 640px) { .choices { grid-template-columns: 1fr; } }
</style>
