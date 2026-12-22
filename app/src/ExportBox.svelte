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
  import { t } from './settings.svelte.js'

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
    <div class="head"><span class="badge"><Export /></span><h2>{t('புத்தகத்தை உருவாக்கு', 'Make the book')}</h2></div>
    <div class="formats">
      {#each [['pdf', FilePdf, 'PDF', t('அச்சிட', 'Ready to print')], ['docx', FileDoc, 'Word', t('மேலும் திருத்த', 'To keep editing')], ['txt', FileText, t('உரை', 'Text'), t('வெறும் உரை', 'Plain text')]] as [format, Icon, name, use] (format)}
        <button class="format" onclick={() => make(format)} disabled={busy}><Icon weight="duotone" /><span>{name}<small>{use}</small></span></button>
      {/each}
    </div>
    <label class="field">{t('தாள்', 'Paper')} <select bind:value={paper}><option value="a5">{t('A5 (நூல்)', 'A5 (book)')}</option><option value="a4">{t('A4 (பெரிய எழுத்து)', 'A4 (large print)')}</option></select></label>
    {#if busy}<p class="notice good" role="status"><CircleNotch class="spin" />{t('உருவாக்கப்படுகிறது…', 'Making the file…')}</p>{/if}
    {#if made}
      <p class="notice good" role="status"><CheckCircle weight="fill" /><span class="grow path">{t('சேமிக்கப்பட்டது:', 'Saved:')} {made}</span>
        <button onclick={() => invoke('show_folder', { file: made }).catch((e) => (error = String(e)))}><FolderOpen />{t('கோப்புறை', 'Show folder')}</button></p>
    {/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
    <small>{t('பக்கத் தலைப்புகளும் எண்களும் சேரா. சில பக்கங்கள் சரிபார்க்கப்படாவிட்டால் கோப்பு வரைவு எனக் குறிக்கும்.', 'Headers and page numbers are left out. If some pages are not checked, the file says it is a draft.')}</small>
  </div>
</section>

<style>
  .head { margin: 0; }
  .notice .path { flex: 1 1 16rem; color: inherit; }
  .formats { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--s2); }
  .format { flex-direction: column; padding: var(--s4) var(--s2); text-align: center; }
  .format :global(svg) { font-size: 1.75rem; color: var(--accent); }
</style>
