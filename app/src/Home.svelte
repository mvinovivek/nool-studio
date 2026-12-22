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
  import Plant from 'phosphor-svelte/lib/Plant'
  import Trash from 'phosphor-svelte/lib/Trash'
  import Warning from 'phosphor-svelte/lib/Warning'
  import Meter from './Meter.svelte'
  import { move } from './motion.js'

  let { onnew, onopened, oncredits } = $props()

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
    const path = await open({ directory: true, title: 'Choose the project folder' })
    if (path) openPath(path)
  }

  async function restore() {
    const zip = await open({ title: 'Choose the backup zip', filters: [{ name: 'Zip', extensions: ['zip'] }] })
    if (!zip) return
    const parent = await open({ directory: true, title: 'Where should the project be put?', defaultPath: await invoke('default_location') })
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
    <h1 class="rise" style="--i: 1">நூல் <small>Nool Studio</small></h1>
    <p class="lead rise" style="--i: 2">பழைய நூல்களைப் பிழையின்றி மீண்டும் அச்சிடுங்கள் <small>Turn a scanned book into clean, checked Tamil text.</small></p>
    <div class="actions rise" style="--i: 3">
      <button class="primary big go" onclick={onnew} disabled={busy}>
        <span>புதிய திட்டம் <small>New project</small></span><span class="orb"><ArrowRight /></span>
      </button>
      <button class="big" onclick={browse} disabled={busy}><FolderOpen /><span>திட்டத்தைத் திற <small>Open a project folder</small></span></button>
      <button class="quiet" onclick={restore} disabled={busy}><ClockCounterClockwise /><span>காப்புப்பிரதியிலிருந்து மீட்டெடு <small>Restore from a backup</small></span></button>
      <button class="quiet" onclick={oncredits}><Heart /><span>நன்றி <small>Credits</small></span></button>
    </div>
    {#if busy}<p class="notice good" role="status"><CircleNotch class="spin" /><span>திறக்கப்படுகிறது… <small>Opening</small></span></p>{/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
  </div>

  <section class="stack rise" style="--i: 2">
    <h2>உங்கள் திட்டங்கள் <small>Your projects</small></h2>
    {#if recent === null}
      {#each [0, 1] as i (i)}<div class="tray"><div class="plate ghost"></div></div>{/each}
    {:else if !recent.length}
      <div class="tray">
        <div class="plate empty">
          <span class="badge"><Plant /></span>
          <p>இன்னும் திட்டங்கள் இல்லை <small>No books yet. Press “New project” to add your first one.</small></p>
        </div>
      </div>
    {:else}
      <ul>
        {#each recent as r, i (r.path)}
          <li class="tray rise" style="--i: {i + 2}" animate:flip={move}>
            {#if r.missing}
              <div class="plate missing">
                <strong>{r.name}</strong>
                <small>Folder not found: {r.path}. If you moved it, use “Open a project folder”.</small>
                <button onclick={() => forget(r.path)}><Trash /><span>பட்டியலிலிருந்து நீக்கு <small>Remove from this list (files are not touched)</small></span></button>
              </div>
            {:else}
              <button class="plate book" onclick={() => openPath(r.path)} disabled={busy}>
                <span class="top"><strong class="grow">{r.name}</strong><span class="orb"><ArrowRight /></span></span>
                <Meter value={r.checked} max={r.pages} />
                <small>{r.checked} / {r.pages} பக்கங்கள் சரிபார்க்கப்பட்டன · pages checked</small>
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
  .home { display: grid; grid-template-columns: minmax(0, 5fr) minmax(0, 6fr); gap: 4rem; padding-top: 4.5rem; align-items: start; }
  .intro { gap: 1.3rem; position: sticky; top: 4.5rem; }
  .mark { display: grid; place-items: center; width: 4.2rem; height: 4.2rem; border-radius: var(--r-md); background: var(--accent); color: var(--on-accent); font-size: 2.3rem; box-shadow: 0 16px 30px -14px var(--accent); }
  h1 { font-size: 3.4rem; }
  h1 small { font-size: 1.15rem; letter-spacing: 0; }
  .lead { font-size: 1.1rem; max-width: 24rem; }
  .actions { display: grid; gap: 0.7rem; justify-items: start; margin-top: 0.6rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.9rem; }
  section, li { min-width: 0; }
  button.book { display: grid; gap: 0.55rem; width: 100%; border: 0; border-radius: calc(var(--r-lg) - 0.4rem); text-align: left; justify-content: stretch; justify-items: stretch; }
  button.book:hover:not(:disabled) { background: var(--panel); transform: translateY(-3px); box-shadow: var(--shadow-lift); }
  button.book:hover:not(:disabled) .orb { transform: translateX(3px); background: var(--accent); color: var(--on-accent); }
  button.book .orb { background: var(--tint); color: var(--accent); }
  .top { display: flex; align-items: center; gap: 0.8rem; font-size: 1.15rem; }
  .missing { display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.6rem; justify-items: start; overflow-wrap: anywhere; border: 1px dashed var(--line-strong); box-shadow: none; }
  .empty { display: flex; gap: 1rem; align-items: center; padding: 2rem 1.4rem; }
  .ghost { height: 7.5rem; animation: pulse 1.4s var(--ease) infinite alternate; }
  @keyframes pulse { to { opacity: 0.45; } }
  @media (max-width: 860px) {
    .home { grid-template-columns: 1fr; gap: 2.5rem; padding-top: 2rem; }
    .intro { position: static; }
  }
</style>
