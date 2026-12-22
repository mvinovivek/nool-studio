<script>
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'
  import KeyForm from './KeyForm.svelte'
  import { local, chooseReader } from './reading.svelte.js'
  import { settings, set, t } from './settings.svelte.js'
  import { typing, setTamil } from './typing.svelte.js'

  let { onback } = $props()
</script>

<main class="page narrow">
  <button class="quiet" onclick={onback}><ArrowLeft />{t('திரும்பு', 'Back')}</button>
  <h1>{t('அமைப்புகள்', 'Settings')}</h1>

  <div class="tray list">
    <label><span>{t('மொழி', 'Language')}<small>{t('பட்டிகளும் செய்திகளும்', 'Menus and messages')}</small></span>
      <select value={settings.lang} onchange={(e) => set('lang', e.currentTarget.value)}>
        <option value="ta">தமிழ்</option>
        <option value="en">English</option>
      </select>
    </label>
    <label><span>{t('தட்டச்சு', 'Typing')}<small>{t('திருத்தும் பெட்டிகளில் (Ctrl+Space). Windows தமிழ் விசைப்பலகையும் வேலை செய்யும்.', 'In the correction boxes (Ctrl+Space). A Windows Tamil keyboard also works.')}</small></span>
      <select value={typing.tamil ? 'ta' : 'en'} onchange={(e) => setTamil(e.currentTarget.value === 'ta')}>
        <option value="ta">{t('ஒலி வழித் தமிழ்', 'Tamil from English letters')}</option>
        <option value="en">{t('அப்படியே', 'As typed')}</option>
      </select>
    </label>
    <label><span>{t('இந்தக் கணினியில் படிப்பது', 'Reader on this computer')}<small>{t('இனி படிக்கும் பக்கங்களுக்கு', 'For pages not read yet')}</small></span>
      <select value={local.reader} onchange={(e) => chooseReader(e.currentTarget.value)}>
        <option value="paddle">PaddleOCR</option>
        <option value="tesseract">Tesseract</option>
        <option value="both">{t('இரண்டும் (பரிந்துரை)', 'Both (recommended)')}</option>
      </select>
    </label>
  </div>
  <KeyForm />
</main>

<style>
  .narrow { max-width: 40rem; }
  h1 { margin: var(--s3) 0 var(--s5); }
  .list { display: grid; margin-bottom: var(--s4); }
  label { display: grid; grid-template-columns: minmax(0, 1fr) 16rem; align-items: center; gap: var(--s4); padding: var(--s4) var(--s5); font-weight: 600; }
  label + label { border-top: 1px solid var(--line); }
  select { width: 100%; }
  @media (max-width: 640px) { label { grid-template-columns: 1fr; gap: var(--s2); } }
</style>
