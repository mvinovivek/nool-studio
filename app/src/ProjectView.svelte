<script>
  import { invoke } from '@tauri-apps/api/core'
  import { save } from '@tauri-apps/plugin-dialog'
  import Archive from 'phosphor-svelte/lib/Archive'
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import FolderOpen from 'phosphor-svelte/lib/FolderOpen'
  import GearSix from 'phosphor-svelte/lib/GearSix'
  import ListMagnifyingGlass from 'phosphor-svelte/lib/ListMagnifyingGlass'
  import ShieldCheck from 'phosphor-svelte/lib/ShieldCheck'
  import Warning from 'phosphor-svelte/lib/Warning'
  import { parts } from './parts.js'
  import Meter from './Meter.svelte'
  import KeyForm from './KeyForm.svelte'
  import ExportBox from './ExportBox.svelte'
  import { t } from './settings.svelte.js'

  let { opened, onchange, onread, onclose, ondoubts, onsettings } = $props()

  let project = $derived(opened.project)
  let list = $derived(parts(project))
  let next = $derived(list.find((p) => p.done < p.total))
  let share = $derived(project.pages ? project.checked.length / project.pages : 0)
  let unsaved = $derived(project.checked.length - project.backed_up)
  let message = $state('')
  let error = $state('')
  let busy = $state(false)

  async function read(part) {
    error = ''
    // start at the first page still to be checked
    const checked = new Set(project.checked)
    let page = part.first
    while (page < part.last && checked.has(page)) page++
    try {
      onchange(await invoke('set_current_page', { page }))
      onread(part.number - 1)
    } catch (e) {
      error = String(e)
    }
  }

  async function resize(e) {
    try {
      onchange(await invoke('set_part_size', { size: Number(e.target.value) }))
    } catch (err) {
      error = String(err)
    }
  }

  async function backUp() {
    error = message = ''
    const day = new Date().toLocaleDateString('en-CA')
    const to = await save({ defaultPath: `${project.name} backup ${day}.zip`, filters: [{ name: 'Zip', extensions: ['zip'] }] })
    if (!to) return
    busy = true
    message = t('காப்புப்பிரதி எடுக்கப்படுகிறது…', 'Backing up…')
    try {
      onchange(await invoke('back_up', { to }))
      message = `${t('காப்புப்பிரதி சேமிக்கப்பட்டது:', 'Backup saved:')} ${to}`
    } catch (e) {
      message = ''
      error = String(e)
    }
    busy = false
  }
</script>

<main class="page">
  <nav class="row">
    <button class="quiet" onclick={onclose}><ArrowLeft />{t('எல்லாத் திட்டங்கள்', 'All projects')}</button>
    <span class="grow"></span>
    <button onclick={backUp} disabled={busy}>{#if busy}<CircleNotch class="spin" />{:else}<Archive />{/if}{t('காப்புப்பிரதி', 'Back up')}</button>
    <button onclick={() => invoke('show_folder').catch((e) => (error = String(e)))}><FolderOpen />{t('கோப்புறை', 'Show folder')}</button>
    <button class="icon" onclick={onsettings} title={t('அமைப்புகள்', 'Settings')} aria-label={t('அமைப்புகள்', 'Settings')}><GearSix /></button>
  </nav>

  <section class="tray hero rise">
    <div class="plate">
      <div class="stack grow">
        <h1>{project.name}</h1>
        <p>{project.checked.length} / {project.pages} {t('பக்கங்கள் சரிபார்க்கப்பட்டன', 'pages checked')} ({Math.round(share * 100)}%) <small>{t('உங்கள் வேலை உடனுக்குடன் சேமிக்கப்படுகிறது.', 'Your work is saved as you go.')}</small></p>
        <Meter value={project.checked.length} max={project.pages} />
        <p class="path">{opened.path}</p>
        {#if next}
          <div>
            <button class="primary big go" onclick={() => read(next)}>
              <span>{t('தொடரவும்: பகுதி', 'Continue with part')} {next.number}</span><span class="orb"><ArrowRight /></span>
            </button>
          </div>
        {:else}
          <p class="notice good"><CheckCircle weight="fill" /><span>{t('எல்லாப் பக்கங்களும் சரிபார்க்கப்பட்டன!', 'Every page is checked.')}</span></p>
        {/if}
      </div>
    </div>
  </section>

  <div class="messages stack">
    {#if opened.note}<p class="notice" role="status"><Warning />{opened.note}</p>{/if}
    {#if message}<p class="notice good" role="status"><ShieldCheck />{message}</p>{/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    {#if unsaved >= 10}
      <p class="notice" role="status">
        <ShieldCheck /><span class="grow">{unsaved} {t('பக்கங்களுக்குக் காப்புப்பிரதி இல்லை', 'pages checked since the last backup')}</span>
        <button onclick={backUp} disabled={busy}>{t('காப்புப்பிரதி எடு', 'Back up now')}</button>
      </p>
    {/if}
  </div>

  <div class="row title">
    <h2 class="grow">{t('பகுதிகள்', 'Parts')}</h2>
    <label class="field">{t('ஒரு பகுதிக்குப் பக்கங்கள்', 'Pages per part')}
      <select value={project.part_size} onchange={resize}>
        {#each [...new Set([5, 10, 20, 50, project.part_size])].sort((a, b) => a - b) as n (n)}
          <option value={n}>{n}</option>
        {/each}
      </select>
    </label>
  </div>
  <ul class="parts">
    {#each list as p (p.number)}
      <li class="rise" style="--i: {p.number}">
        <button class="part" class:done={p.done === p.total} class:next={p.number === next?.number} onclick={() => read(p)}>
          <span class="top"><strong>{t('பகுதி', 'Part')} {p.number}</strong>{#if p.done === p.total}<CheckCircle weight="fill" aria-label="done" />{/if}</span>
          <small>{t('பக்கம்', 'Pages')} {p.first}-{p.last}</small>
          <Meter value={p.done} max={p.total} />
          <small>{p.done === 0 ? t('தொடங்கவில்லை', 'Not started') : p.done === p.total ? t('முடிந்தது', 'Done') : `${p.done} / ${p.total}`}</small>
        </button>
      </li>
    {/each}
  </ul>

  <h2 class="title">{t('முடிக்கும் வேலை', 'Finishing the book')}</h2>
  <div class="finish">
    <ExportBox />
    <div class="stack">
      <button class="tile" onclick={ondoubts}>
        <span class="badge"><ListMagnifyingGlass /></span>
        <span class="grow">{t('ஐயச் சொற்கள்', 'Doubtful words')}<small>{t('மீண்டும் வருபவற்றை ஒரே முறையில் தீர்க்கலாம்', 'Settle repeated ones together')}</small></span>
        <ArrowRight />
      </button>
      <KeyForm />
    </div>
  </div>
</main>

<style>
  nav { margin-bottom: var(--s4); }
  .hero .stack { gap: var(--s3); }
  .messages { margin-top: var(--s4); }
  .title { margin: var(--s6) 0 var(--s3); }
  .parts { list-style: none; margin: 0; padding: 0; display: grid; gap: var(--s3); grid-template-columns: repeat(auto-fill, minmax(12rem, 1fr)); }
  button.part { display: grid; gap: var(--s2); width: 100%; height: 100%; padding: var(--s4); border-color: var(--line); text-align: left; justify-content: stretch; align-content: start; justify-items: stretch; }
  button.part.next { border-color: var(--accent); }
  button.part.done { background: var(--tint); }
  .top { display: flex; justify-content: space-between; align-items: center; color: var(--ink); }
  .top :global(svg) { color: var(--accent); font-size: 1.25rem; }
  .finish { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--s4); align-items: start; }
  button.tile { justify-content: flex-start; gap: var(--s3); padding: var(--s4) var(--s5); }
  @media (max-width: 860px) {
    .finish { grid-template-columns: 1fr; }
  }
</style>
