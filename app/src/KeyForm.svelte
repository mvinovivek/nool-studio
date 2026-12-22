<script>
  import { invoke } from '@tauri-apps/api/core'
  import Key from 'phosphor-svelte/lib/Key'
  import ShieldCheck from 'phosphor-svelte/lib/ShieldCheck'
  import Question from 'phosphor-svelte/lib/Question'
  import Warning from 'phosphor-svelte/lib/Warning'
  import { t } from './settings.svelte.js'

  let { onsaved = () => {} } = $props()
  const id = $props.id()
  let has = $state(false)
  let changing = $state(false)
  let key = $state('')
  let error = $state('')

  invoke('has_key').then((h) => (has = h))

  async function save(value) {
    error = ''
    try {
      await invoke('save_key', { key: value })
      has = value.trim() !== ''
      key = ''
      changing = false
      onsaved()
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="key tray">
  <div class="plate stack">
    {#if has && !changing}
      <div class="head"><span class="badge"><ShieldCheck /></span><p>{t('Sarvam சாவி சேமிக்கப்பட்டுள்ளது', 'Sarvam key is saved')}</p></div>
      <div class="row">
        <button onclick={() => (changing = true)}>{t('மாற்று', 'Change')}</button>
        <button class="quiet" onclick={() => save('')}>{t('நீக்கு', 'Remove')}</button>
      </div>
    {:else}
      <form class="stack" onsubmit={(e) => { e.preventDefault(); if (key.trim()) save(key) }}>
        <div class="row"><span class="badge"><Key /></span><label class="grow" for={id}>{t('Sarvam சாவி', 'Sarvam key')}<small>{t('பக்கங்களைப் படிக்கத் தேவை', 'Needed to read pages')}</small></label></div>
        <div class="row">
          <input {id} class="grow" type="password" bind:value={key} autocomplete="off" />
          <button class="primary" disabled={!key.trim()}>{t('சேமி', 'Save')}</button>
          {#if changing}<button type="button" onclick={() => (changing = false)}>{t('ரத்து', 'Cancel')}</button>{/if}
        </div>
        <small>{t('சாவி இந்தக் கணினியின் Windows கடவுச்சொல் பெட்டகத்தில் இருக்கும்; திட்டத்தில் அல்ல.', "The key is kept in Windows' password store on this computer, not in the project.")}</small>
      </form>
    {/if}
    {#if !has}
    <details>
      <summary><Question />{t('சாவி எப்படிப் பெறுவது?', 'How do I get a key?')}</summary>
      <ol>
        <li>{t('உங்கள் இணைய உலாவியில் dashboard.sarvam.ai திறக்கவும்.', 'Open dashboard.sarvam.ai in your web browser.')}</li>
        <li>{t('கணக்கு உருவாக்கவும்.', 'Make an account.')}</li>
        <li>{t('API key பகுதியில் சாவியை நகலெடுக்கவும்.', 'Find the API keys section and copy your key.')}</li>
        <li>{t('இங்கே ஒட்டி “சேமி” அழுத்தவும்.', 'Paste it here and press Save.')}</li>
      </ol>
      <p>{t('ஒரு பக்கத்துக்கு ஏறத்தாழ ₹0.50 + GST, உங்கள் Sarvam கணக்கிலிருந்து. ஒவ்வொரு முறையும் செயலி செலவைக் காட்டும். சாவியைக் கடவுச்சொல் போலப் பாதுகாக்கவும்.', 'Reading costs about ₹0.50 a page plus GST, taken from your Sarvam account. The app shows the cost before every run. Treat the key like a password.')}</p>
    </details>
  {/if}
    {#if error}<p class="error" role="alert"><Warning />{error}</p>{/if}
  </div>
</div>

<style>
  .key { width: 100%; text-align: left; }
  .head { margin: 0; }
  summary { display: flex; align-items: center; gap: 0.5rem; cursor: pointer; font-weight: 600; font-size: 0.85rem; list-style: none; }
  details ol, details p { font-size: 0.85rem; margin: 0.7rem 0 0; }
</style>
