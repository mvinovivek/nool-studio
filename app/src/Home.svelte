<script>
  import { invoke } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'
  import { flip } from 'svelte/animate'
  import ArrowRight from 'phosphor-svelte/lib/ArrowRight'
  import BookOpenText from 'phosphor-svelte/lib/BookOpenText'
  import ClockCounterClockwise from 'phosphor-svelte/lib/ClockCounterClockwise'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import Heart from 'phosphor-svelte/lib/Heart'
  import FolderOpen from 'phosphor-svelte/lib/FolderOpen'
  import GearSix from 'phosphor-svelte/lib/GearSix'
  import Plant from 'phosphor-svelte/lib/Plant'
  import Trash from 'phosphor-svelte/lib/Trash'
  import Warning from 'phosphor-svelte/lib/Warning'
  import Meter from './Meter.svelte'
  import { move } from './motion.js'
  import { t } from './settings.svelte.js'

  let { onnew, onopened, oncredits, onsettings } = $props()

  let recent = $state(null)
  let busy = $state(false)
  let error = $state('')

  async function refresh() {
    try {
      recent = await invoke('recent_projects')
    } catch (e) {
      recent = []
      error = String(e)
    }
  }
  refresh()

  async function openPath(path) {
    error = ''
    busy = true
    try {
      onopened(await invoke('open_project', { path }))
    } catch (e) {
      error = String(e)
    }
    busy = false
  }

  async function browse() {
    const path = await open({ directory: true, title: t('திட்டக் கோப்புறையைத் தேர்ந்தெடுக்கவும்', 'Choose the project folder') })
    if (path) openPath(path)
  }

  async function restore() {
    const zip = await open({ title: t('காப்புப்பிரதி zip-ஐத் தேர்ந்தெடுக்கவும்', 'Choose the backup zip'), filters: [{ name: 'Zip', extensions: ['zip'] }] })
    if (!zip) return
    const parent = await open({ directory: true, title: t('திட்டத்தை எங்கே வைக்க வேண்டும்?', 'Where should the project be put?'), defaultPath: await invoke('default_location') })
    if (!parent) return
    error = ''
    busy = true
    try {
      onopened(await invoke('restore_backup', { zip, parent }))
    } catch (e) {
      error = String(e)
    }
    busy = false
  }

  async function forget(path) {
    await invoke('forget_project', { path })
    refresh()
  }
</script>

<main class="page home">
  <div class="intro stack">
    <span class="mark rise"><BookOpenText weight="duotone" /></span>
    <h1 class="rise" style="--i: 1">{t('நூல்', 'Nool Studio')}</h1>
    <p class="lead rise" style="--i: 2">{t('பழைய நூல்களைப் பிழையின்றி மீண்டும் அச்சிடுங்கள்', 'Turn a scanned book into clean, checked Tamil text.')}</p>
    <div class="actions rise" style="--i: 3">
      <button class="primary big go" onclick={onnew} disabled={busy}>
        <span>{t('புதிய திட்டம்', 'New project')}</span><span class="orb"><ArrowRight /></span>
      </button>
      <button class="big" onclick={browse} disabled={busy}><FolderOpen />{t('திட்டத்தைத் திற', 'Open a project folder')}</button>
      <button class="quiet" onclick={restore} disabled={busy}><ClockCounterClockwise />{t('காப்புப்பிரதியிலிருந்து மீட்டெடு', 'Restore from a backup')}</button>
      <button class="quiet" onclick={onsettings}><GearSix />{t('அமைப்புகள்', 'Settings')}</button>
      <button class="quiet" onclick={oncredits}><Heart />{t('நன்றி', 'Credits')}</button>
    </div>
    {#if busy}<p class="notice good" role="status"><CircleNotch class="spin" />{t('திறக்கப்படுகிறது…', 'Opening…')}</p>{/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
  </div>

  <section class="stack rise" style="--i: 2">
    <h2>{t('உங்கள் திட்டங்கள்', 'Your projects')}</h2>
    {#if recent === null}
      {#each [0, 1] as i (i)}<div class="tray"><div class="plate ghost"></div></div>{/each}
    {:else if !recent.length}
      <div class="tray">
        <div class="plate empty">
          <span class="badge"><Plant /></span>
          <p>{t('இன்னும் திட்டங்கள் இல்லை. முதல் நூலைச் சேர்க்க “புதிய திட்டம்” அழுத்தவும்.', 'No books yet. Press “New project” to add your first one.')}</p>
        </div>
      </div>
    {:else}
      <ul>
        {#each recent as r, i (r.path)}
          <li class="tray rise" style="--i: {i + 2}" animate:flip={move}>
            {#if r.missing}
              <div class="plate missing">
                <strong>{r.name}</strong>
                <small>{t('கோப்புறை கிடைக்கவில்லை:', 'Folder not found:')} {r.path}. {t('இடம் மாற்றியிருந்தால் “திட்டத்தைத் திற” பயன்படுத்தவும்.', 'If you moved it, use “Open a project folder”.')}</small>
                <button onclick={() => forget(r.path)}><Trash />{t('பட்டியலிலிருந்து நீக்கு (கோப்புகள் அப்படியே இருக்கும்)', 'Remove from this list (files are not touched)')}</button>
              </div>
            {:else}
              <button class="plate book" onclick={() => openPath(r.path)} disabled={busy}>
                <span class="top"><strong class="grow">{r.name}</strong><span class="orb"><ArrowRight /></span></span>
                <Meter value={r.checked} max={r.pages} />
                <small>{r.checked} / {r.pages} {t('பக்கங்கள் சரிபார்க்கப்பட்டன', 'pages checked')}</small>
                <small class="path">{r.path}</small>
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</main>

<style>
  .home { display: grid; grid-template-columns: 20rem minmax(0, 1fr); gap: var(--s7); padding-top: var(--s7); align-items: start; }
  .intro { position: sticky; top: var(--s7); }
  .mark { display: flex; color: var(--accent); font-size: 2.5rem; }
  .lead { font-size: 1rem; }
  .actions { display: grid; gap: var(--s2); }
  .actions button { justify-content: flex-start; }
  .actions button.go { justify-content: space-between; }
  h2 { min-height: 2.5rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--s3); }
  section, li { min-width: 0; }
  button.book { display: grid; gap: var(--s2); width: 100%; border: 0; border-radius: var(--r-lg); text-align: left; justify-content: stretch; justify-items: stretch; }
  .top { display: flex; align-items: center; gap: var(--s3); font-size: 1.05rem; }
  .missing { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--s2); justify-items: start; overflow-wrap: anywhere; }
  .empty { display: flex; gap: var(--s4); align-items: center; }
  .ghost { height: 7rem; animation: pulse 1.4s ease-in-out infinite alternate; }
  @keyframes pulse { to { opacity: 0.45; } }
  @media (max-width: 760px) {
    .home { grid-template-columns: 1fr; gap: var(--s6); padding-top: var(--s5); }
    .intro { position: static; }
  }
</style>
