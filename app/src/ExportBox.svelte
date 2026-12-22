<script>
  import { invoke } from '@tauri-apps/api/core'
  import CircleNotch from 'phosphor-svelte/lib/CircleNotch'
  import CheckCircle from 'phosphor-svelte/lib/CheckCircle'
  import Export from 'phosphor-svelte/lib/Export'
  import FileDoc from 'phosphor-svelte/lib/FileDoc'
  import FilePdf from 'phosphor-svelte/lib/FilePdf'
  import FileText from 'phosphor-svelte/lib/FileText'
  import FolderOpen from 'phosphor-svelte/lib/FolderOpen'
  import Warning from 'phosphor-svelte/lib/Warning'

  let paper = $state('a5')
  let busy = $state(false)
  let made = $state('')
  let error = $state('')

  async function make(format) {
    busy = true
    error = made = ''
    try {
      made = await invoke('export_book', { format, paper, day: new Date().toLocaleDateString('en-CA') })
    } catch (e) {
      error = String(e)
    }
    busy = false
  }
</script>

<section class="tray">
  <div class="plate stack">
    <div class="head"><span class="badge"><Export /></span><h2>புத்தகத்தை உருவாக்கு <small>Make the book</small></h2></div>
    <div class="formats">
      {#each [['pdf', FilePdf, 'PDF', 'Ready to print'], ['docx', FileDoc, 'Word', 'To keep editing'], ['txt', FileText, 'உரை', 'Plain text']] as [format, Icon, name, use] (format)}
        <button class="format" onclick={() => make(format)} disabled={busy}><Icon weight="duotone" /><span>{name}<small>{use}</small></span></button>
      {/each}
    </div>
    <label class="field">தாள் · Paper <select bind:value={paper}><option value="a5">A5 (book)</option><option value="a4">A4 (large print)</option></select></label>
    {#if busy}<p class="notice good" role="status"><CircleNotch class="spin" />உருவாக்கப்படுகிறது… · Making the file</p>{/if}
    {#if made}
      <p class="notice good" role="status"><CheckCircle weight="fill" /><span class="grow path">சேமிக்கப்பட்டது · Saved: {made}</span>
        <button onclick={() => invoke('show_folder').catch((e) => (error = String(e)))}><FolderOpen />கோப்புறை · Show folder</button></p>
    {/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    <small>Headers and page numbers are left out. If some pages are not checked, the file says it is a draft.</small>
  </div>
</section>

<style>
  .head { margin: 0; }
  .notice .path { flex: 1 1 16rem; color: inherit; }
  .formats { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.6rem; }
  .format { flex-direction: column; border-radius: var(--r-md); padding: 1.1rem 0.5rem; text-align: center; }
  .format :global(svg) { font-size: 2.2rem; color: var(--accent); }
  .format:hover:not(:disabled) { transform: translateY(-3px); }
</style>
