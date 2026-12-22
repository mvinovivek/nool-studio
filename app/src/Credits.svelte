<script>
  // Who the app owes its checks to. Kept in step with docs/credits.md.
  import ArrowLeft from 'phosphor-svelte/lib/ArrowLeft'

  let { onback } = $props()

  const words = [
    ['கணியம் அறக்கட்டளை · Kaniyam Foundation', 'Tamil word frequencies (all_tamil_words), and its contributors.', 'Public Domain', 'github.com/KaniyamFoundation/all_tamil_words'],
    ['சொற்குவை · Sorkuvai', 'செந்தமிழ்ச் சொற்பிறப்பியல் அகரமுதலித் திட்ட இயக்ககம், Government of Tamil Nadu. Site designed and maintained by கார்க்கி ஆராய்ச்சி நிறுவனம் (Karky Research Foundation).', 'CC BY-SA 4.0', 'sorkuvai.tn.gov.in'],
    ['Miron Winslow', 'A Comprehensive Tamil and English Dictionary, 1862. Digitised by the Digital Dictionaries of South Asia, University of Chicago.', 'Out of copyright', 'dsal.uchicago.edu/dictionaries/winslow'],
    ['நீச்சல்காரன் · Neechalkaran', 'Tamil-corpus, where the Winslow and Sorkuvai files were gathered from.', '', 'github.com/neechalkaran/Tamil-corpus'],
  ]
  const tools = [
    ['ThamizhiMorph', 'K. Sarveswaran and colleagues. Recognises inflected words.', 'Apache-2.0'],
    ['PaddleOCR, PP-OCRv5 Tamil', 'Reads the pages on this computer.', 'Apache-2.0'],
    ['Tesseract, with Leptonica', 'Reads the pages on this computer.', 'Apache-2.0 and BSD-2; other libraries under their own'],
    ['Typst', 'Makes the PDF.', 'Apache-2.0'],
    ['PDFium, ONNX Runtime, DirectML', 'Show the pages and run the reading.', 'Their own licences'],
    ['Noto Tamil, Plus Jakarta Sans', 'The letters.', 'OFL-1.1'],
    ['Phosphor Icons, Tauri, Svelte', 'Icons and screens.', 'MIT or Apache-2.0'],
  ]
</script>

<main class="page narrow">
  <button class="quiet rise" onclick={onback}><ArrowLeft /><span>திரும்பு <small>Back</small></span></button>
  <h1 class="rise" style="--i: 1">நன்றி <small>Credits. This app exists because these people shared their work.</small></h1>

  <h2 class="rise" style="--i: 2">சொற்களும் அகராதிகளும் <small>Words and dictionaries</small></h2>
  <ul>
    {#each words as [name, what, terms, at], i (name)}
      <li class="tray rise" style="--i: {i + 3}">
        <div class="plate">
          <strong>{name}</strong>
          <p>{what}</p>
          <small>{terms}{terms ? ' · ' : ''}{at}</small>
        </div>
      </li>
    {/each}
  </ul>
  <p class="note">The word list made from these is offered under CC BY-SA 4.0 (creativecommons.org/licenses/by-sa/4.0).</p>

  <h2>கருவிகள் <small>Tools</small></h2>
  <ul>
    {#each tools as [name, what, terms] (name)}
      <li class="tray"><div class="plate"><strong>{name}</strong><p>{what}</p><small>{terms}</small></div></li>
    {/each}
  </ul>
</main>

<style>
  .narrow { max-width: 46rem; user-select: text; }
  h1 { margin: 1rem 0 1.8rem; }
  h2 { margin: 2rem 0 0.9rem; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.7rem; }
  strong { font-size: 1.05rem; }
  .note { margin-top: 1rem; font-size: 0.9rem; }
  small { overflow-wrap: anywhere; }
</style>
