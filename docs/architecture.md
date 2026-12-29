# How the app is built

Tauri 2. All logic is Rust (`app/src-tauri/src`); the window is Svelte 5 (`app/src`).
The web view holds no files and never names a folder for page work: Rust keeps the one open project.

## Rust modules
| File | Job |
|---|---|
| `lib.rs` | Commands the window calls, the list of recent projects, the Sarvam key |
| `project.rs` | The project folder: create, open, save, page pictures, backup, restore |
| `ocr.rs` | A run over a range of pages: plan the cost, read, check, store |
| `paddle.rs` | PP-OCRv5 Tamil detection and recognition through ONNX Runtime |
| `typing.rs` | For typing by sound: words that sound alike, ranked by the word list (letters: `translit.js`) |
| `tesseract.rs` | Runs the shipped `tesseract.exe` on a page and gathers its words into lines |
| `sarvam.rs` | Sarvam Document AI |
| `source.rs` | The person's own text: read `.docx`/`.txt`, cut into pages, find each scanned page in it |
| `lexicon.rs` | Is this a Tamil word: word list, ThamizhiMorph models, sandhi, compounds |
| `checks.rs` | Compare the two readings and flag doubtful words |
| `difflib.rs` | Python's `SequenceMatcher`, so results match the Python original |
| `rules.rs` | The lines printed under the header and above the footnotes, the page's tilt, and footnote marks |
| `layout.rs` | Say what each line is: verse, commentary, heading, header and so on |
| `review.rs` | The text being proofread, edits, undo, accepted words, grouped doubts |
| `export.rs` | Word, PDF (through Typst) and plain text; where each paragraph or stanza begins |

`checks.rs`, `lexicon.rs`, `layout.rs` and the paragraph rules in `export.rs` are ports from `murugavel-ocr`.

## Screens (`app/src`)
`App.svelte` switches between `Home`, `NewProject`, `ProjectView`, `Viewer`, `Doubts`, `Settings` and `Credits`.
The text side of `Viewer` is `ReviewText` (words) or `LayoutText` (paragraphs, stanzas, line order).
`TamilInput` is every correction box that types Tamil by sound (`translit.js`, `typing.svelte.js`). `ReadBar` is the
reading offer and progress, `ExportBox` and `KeyForm` the cards on the project screen, `Meter` a progress bar.
`settings.svelte.js` holds the menu language and `t(tamil, english)`, which every label goes through.
`roles.js` names the line kinds. `reading.svelte.js` keeps an OCR run alive across screens.
The look is described in `design.md`.

## The project folder
    <name>/
      project.json      name, page count, part size, current page, checked pages, hash of book.pdf, kind
      book.pdf          copy of the scan, read-only, verified on opening
      source.txt        only for projects made from the person's text
      pages/            page pictures, 2400 px wide, rebuilt from book.pdf when missing
      ocr/paddle/       pNNNN.json: lines and boxes read on this computer
      ocr/tesseract/    the same from Tesseract, when chosen
      ocr/sarvam/       pNNNN.md: Sarvam's answer; pNNNN.job: the job number
      review/           pNNNN.json: the text being proofread; accepted.json
      history/          last 100 states of project.json; review/: last 50 versions of each page
      exports/          finished files
      README.txt

The app also keeps `recent.json` in `%LOCALAPPDATA%\org.noolstudio.desktop`.

### A page of text (`review/pNNNN.json`)
    { "format": 1, "lines": [
      { "box": [left, top, right, bottom], "role": "verse", "indent": 2, "cont": false, "para": true,
        "words": [ { "t": "word", "level": 0, "why": [], "suggest": [] } ] } ] }

`level` is 0 (no doubt) to 3 (strongest). `why` holds English reasons; `ReviewText.svelte` translates them.
Roles: prose, verse, anvaya, gloss, quote, source, heading, footnote, header, page_number, noise.

`para` is written only once the person has arranged the line: it says whether a paragraph or stanza begins here.
Without it `export.rs` decides from the role, indent and opening words. `page_text` also returns `starts`, the same
answer for every line, so the Layout view shows what the finished book will have.

Edits (`edit_text`): correct a word, change or add a line, set role, indent or paragraph start, move a line, group
lines, find stanzas, split a line at a word, remove lines. Each is undone as one step.

**Find stanzas** breaks after lines ending in a verse number; without any, where the distance between two lines is
over 1.35 times the usual one among the chosen lines. Pasted text has no real boxes, so only numbers work there.

## Reading a page
1. Render the page with PDFium.
2. PaddleOCR, Tesseract or both read it here, as chosen on the read bar. Each result is saved.
3. Either Sarvam reads a one-page PDF (saved), or the matching stretch of the person's text is found.
4. `checks.rs` uses the first text as the base and the chosen reader for line boxes and as second reading. With both,
   PaddleOCR gives the boxes; a word either one reads as Sarvam did is not doubted, one both read otherwise is.
   It flags disagreements, words the lexicon does not know, sandhi mismatches, broken letter order,
   other scripts, and verse lines that do not rhyme.
   A refrain set apart at the right margin is matched by itself; one the text has lost is kept and flagged.
5. At the end of the run `layout.rs` sets line roles across all the new pages, and `review.rs` stores them.

A project with text and no scan skips 1 to 3 and checks the dictionary and sandhi only.

### What the printed lines settle (`rules.rs`, `layout.rs`)
- Above the line under the header: header or page number. Below the short line at the left margin: footnotes.
- `*`, `+`, `++`, `x`, `O` before a footnote are taken from the readers on this computer when the text lost them.
  Marks inside the verse are kept, and `†` or `**` is corrected from the footnotes on the page. Lost ones are not restored.
- Footnotes wait until the poem ends, so they never cut it. A note's lines are joined where they fill the width.
- From a numbered title to a line ending in "(1)" is verse. A stanza begins at a wider gap, or after a line
  that has a refrain at the right margin.
- A song cut by the end of a part is known by its margins: prose begins and ends line after line at the same ones.
  Reading in parts of 5, 7 or 10 pages gave the same result as all 50 at once.
- A page without these lines is handled as before.

Tried on Thiruppugazh with commentary, vol. 4, pages 401-450, with Google Docs text (2026-12-29): a mark was
found for the first note on all 40 pages with footnotes (sometimes the wrong one, `*` for `+`), and all 23 titled verses were recognised. Before, none were.
Pages 251-300, not seen while the rules were written: 20 of 21 verses at first, 21 after four fixes. Tesseract's own
reading stood in for the text there, so that run says nothing about spelling.

## Rules that protect work and money
- A file is written beside the old one, flushed, then renamed over it.
- A page that has review text is never made again from OCR.
- A page Sarvam has answered is never sent again; the job number is written as soon as it arrives.
- Only one reading run at a time, and only one copy of the app.
- Restoring a backup and exporting never replace an existing file.
- Folder names from the person are cleaned of path characters and Windows reserved names.

## Commands the window calls
Projects: `default_location`, `recent_projects`, `forget_project`, `create_project`, `open_project`,
`restore_backup`, `back_up`, `show_folder`, `set_current_page`, `set_checked`, `set_part_size`, `page_image`.
Typing: `tamil_words`.
Reading: `ocr_plan`, `ocr_run`, `ocr_stop` (progress arrives as the `ocr-progress` event), `has_key`, `save_key`.
Text: `page_text`, `edit_text`, `undo_text`, `accept_word`, `list_doubts`, `settle_word`.
Output: `export_book`.

The window's content policy allows only the app's own files and messages to Rust; Sarvam is called from Rust.

## Known limits
- Index pages and tables have no special handling.
- A line cannot be added above the first line of a page.
- Own-text matching can bring in a few lines of a neighbouring page.
- Line boxes are upright rectangles; badly skewed photographs have not been tried.
