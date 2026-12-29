# Plan: a desktop app for proofreading and typesetting Tamil books

Written 2026-12-22. `nool-studio` is a working name.
How the built app works is in `architecture.md`; where this file's first plans differ, that one is right.

## Who and why
Devotees who own books want their text. They run the OCR themselves and need less proofreading and formatting work.
They have no programming tools and no technical background.

This is separate from `murugavel-ocr`, which is for many volunteers proofreading one book.

## Two ways in
| | A: own Sarvam key | B: Google Docs text |
|---|---|---|
| Input | PDF | Pasted text or .docx, plus the PDF if they have it |
| Checks | Sarvam against PaddleOCR, dictionary, sandhi, verse rhyme | With the scan: the same, on their text. Without: dictionary and sandhi |
| Scan beside the text | yes | only if the PDF is added |

Both then share: review, structure marking, formatting, export to Word and PDF.

## Design
- Tauri 2, Rust for all logic, web interface (Svelte, as in the review client, so screens can be borrowed).
- Interface in Tamil or English, large text, automatic saving. One folder per book.
- One person, one decision per word. No voting.
- Sarvam key stored in the Windows credential store. Show the cost before each run. Never pay twice for a page.
- Page images from the PDF: pdfium. Second reading: PaddleOCR (PP-OCRv5 Tamil) on CPU, with Tesseract as tie-breaker, both bundled.
  Run Paddle from Rust through ONNX Runtime so no Python is shipped (trial 4).
- PDF output: Typst. Word output: kept, so people can edit afterwards.
- Font: Noto Serif/Sans Tamil (open licence). Nirmala, used in the trial, is Microsoft's and cannot be bundled.
- Page images and keys stay on the person's computer, except what is sent to Sarvam.

## Projects and keeping work safe (built 2026-12-22)
- One project per book: an ordinary folder (default `Documents\Nool Studio\<name>`) holding `project.json`,
  `book.pdf`, `pages/`, `ocr/`, `review/`, `history/`, `exports/`. It can be moved or copied.
- Parts are page ranges (default 10 pages). Progress is stored per page, so the part size can change at any time.
- The PDF is copied, marked read-only and checked by hash on opening.
- Saves go to a new file that then replaces the old one. The last 100 saved states are kept; a damaged
  `project.json` is restored from them.
- Backup writes a zip of everything except the page pictures. Unzip and open the folder to restore.
- Only one copy of the app can run.

Rules for the steps to come:
- Paid OCR results are written once to `ocr/` and never overwritten or re-bought.
- Corrections go to `review/`, one file per page, with earlier versions kept.
- OCR runs one part at a time, with the cost shown first.
- A reminder to back up appears after 10 newly checked pages. Restore from a backup is on the first screen.

## Review screen
Without a scan about one word in five is flagged (see below), so a plain list of flags is not enough.
Built: levels of likelihood shown by colour, repeated words decided once, accepted words remembered per project,
jumping word to word by keyboard.

## Trials (2026-12-22)

### 1. Catching errors without a GPU (`trials/ocr/flag_recall.py`)
10 look-alike errors planted per page in Sarvam's text, 20 pages of vol. 4, 3 random seeds (600 errors).

| Setup | Caught | Words flagged |
|---|---|---|
| Sarvam + Surya + Tesseract (old project, needs GPU) | 82% | 5.2% |
| Sarvam + Tesseract | 72% | 6.7% |
| Sarvam + PaddleOCR on CPU | 80% | 8.6% |
| Sarvam + PaddleOCR + Tesseract (option A) | 80% | 5.7% |
| Dictionary only (option B) | 84% | 21.3% |
| Dictionary only, without the Kaniyam list | 91% | 27.3% |

Read with care:
- Planted errors are single-letter swaps. Real OCR errors also drop words and lines, and make other real words.
  These figures compare setups; they are not the app's miss rate.
- Option A is 2 points behind the GPU setup. PaddleOCR (`paddle_cpu.py`, `with_paddle.py`; mobile models,
  13 MB, paddlepaddle 3.2.1) took 3-8 s a page on a 28-core PC. A laptop will be slower; not measured.
- The dictionary-only rows do not include the sandhi rule.

### 2. Typst with Tamil (`trials/typst/make.py`)
Letters shape correctly. Typst has no Tamil hyphenation, so justified lines had large gaps.
Adding soft hyphens between syllables in long words fixed this on the pages looked at (`out/clean-2.png`).
It draws a hyphen at the break; whether readers want that is open.
Used the Typst command-line tool 0.14.2. Bundling that program with the app is simpler than embedding the library.

### 3. ThamizhiMorph in Rust (`trials/morph/`)
A matcher of about 150 lines reads the model files directly. Same accept/reject as the Python library on all
4,323 test words. Models load in 23 ms; the words take 119 ms.

### 4. PaddleOCR from Rust (`trials/paddle/`)
Official ONNX models from Hugging Face (`PaddlePaddle/PP-OCRv5_mobile_det_onnx`, `PaddlePaddle/ta_PP-OCRv5_mobile_rec_onnx`).
Caught 80% with Tesseract (6.3% flagged), 81% alone, like the Python run. 20 pages took 49 s against 105 s.
78.5% of words are identical and in the same order as Python's: line boxes and resizing are simpler here.
`ort` is pinned to 2.0.0-rc.10 (newer needs Rust 1.92; installed 1.89). Program is 20 MB, models 13 MB.
Not tried: running on a PC without development tools, and whether `DirectML.dll` must ship with it.

These are the latest Tamil models found (2026-12-22): PaddleOCR 3.8.0 and PP-OCRv6 bring no new Tamil recognition.

### 5. Cleaning up the page image (`trials/ocr/preprocess.py`)
Share of 2,840 reviewed words read, in order. Compare down a column, not across: reading order differs.

| Treatment | PaddleOCR | Tesseract |
|---|---|---|
| as scanned | 73.3% | 82.1% |
| more contrast | 73.8% | 82.3% |
| sharpen | 72.9% | 69.8% |
| black and white | 60.1% | 77.0% |
| thicker strokes | 69.4% | 84.9% |
| slight blur | 68.1% | 85.5% |
| shrink to 70% | 72.2% | 85.8% |
| enlarge to 150% | 73.6% | 71.4% |

Leave PaddleOCR's image alone. Shrinking Tesseract's copy may help; its effect on flags is not measured.
One book, clean scans. Phone photos need their own test (straighten, crop, even lighting). Sarvam not tried.

### 6. Choice of on-computer reader, on three books (2026-12-22)
20 pages of each, Sarvam as base, the app's own checks and word list; 600 planted errors per cell, no approved words.
Words flagged / planted errors caught.

| Book | PaddleOCR | Tesseract | Both |
|---|---|---|---|
| Murugavel Panniru Thirumurai vol. 4 | 5.7% / 81% | 3.3% / 75% | 2.0% / 80% |
| Arunagirinathar Adichuvattil (1981, slanted type) | 15.0% / 68% | 9.7% / 70% | 7.6% / 66% |
| Pazhani Thiruvayiram (1915) | 56.7% / 92% | 37.6% / 90% | 33.8% / 90% |

Both is the default. Cleaning up the page image did not help PaddleOCR on the second book.
Gemini Flash (not in the app) agreed with Sarvam on 81% of words on the 1915 book, PaddleOCR on 20%; kept out
because Sarvam is to be the only cloud reader. No pure-Rust reader with its own Tamil model was found.
The two new books are not in this repository: no licence is stated for them.

## Licences
| Part | Licence | State |
|---|---|---|
| ThamizhiMorph | Apache-2.0 | fine, include the notice |
| Kaniyam word list (all_tamil_words) | "Public Domain" in its README | used, credited. An earlier note here said no licence was seen; that was wrong |
| Sorkuvai words | CC BY-SA 4.0 (sorkuvai.tn.gov.in/disclaimer) | used, credited; the shipped word list takes the same licence |
| Winslow 1862 | book out of copyright; the digital copy states no terms | used, credited |
| The other dictionary files in Neechalkaran's Tamil-corpus | McAlpin CC BY-NC-ND; TVA needs permission; others none found | **not used** since 2026-12-22 |
| Tesseract, tam data | Apache-2.0 | fine |
| PaddleOCR and PP-OCRv5 models | Apache-2.0 (check the model cards) | fine |
| Typst | Apache-2.0 | fine, licence shipped beside it |
| PDFium build | see the shipped licence file | fine |
| DirectML, Visual C++ runtime | Microsoft redistribution terms | licence shipped for DirectML; read the terms before release |
| ONNX Runtime (through `ort`) | MIT | fine |
| Noto Tamil fonts, Plus Jakarta Sans | OFL-1.1 | fine |
| Phosphor icons, Svelte | MIT | fine |

## Steps
1. ~~App shell: projects, parts, page viewer, backup.~~ Done 2026-12-22.
2. ~~OCR per part and the checks.~~ Done 2026-12-22, without Tesseract (PaddleOCR alone caught 81% in trial 1).
   The Rust checks give the same 177 flags as the Python ones on 3,783 words. Not yet run against the real
   Sarvam service. Was: Sarvam run with key, cost and resume. PaddleOCR in ONNX (try this first), Tesseract. Port `lexicon.py`, `common.py`, `hybrid.py` to Rust, checked
   against the Python output on the same pages.
3. ~~Review screen.~~ First version done 2026-12-22. Open: reasons in Tamil, adding a line at the top of a page.
4. ~~Structure, Typst and Word export.~~ Done 2026-12-22. Line roles agree with `layout.py` on 754 of 759 lines;
   header detection differs on purpose for short parts.
5. ~~Installer.~~ Published 2026-12-22 as the test release v0.1.0 (about 74 MB); v0.2.0 on 2026-12-29. Still to do: install on a clean PC;
   two or three devotees try it while we watch.
6. ~~Own text.~~ Done 2026-12-22. With the scan, each page is found inside the person's text using PaddleOCR.
   Tested with cached OCR text standing in for Google Docs output, on 4 pages.

7. ~~Visual design.~~ Done 2026-12-22: grass green, Phosphor icons, motion; see `design.md`.

8. ~~After the first use.~~ Done 2026-12-22: Tesseract as a choice of reader, Tamil typing by sound, Layout view
   (stanzas, find stanzas, split a line, delete a word), one menu language, Settings. A run with the real Sarvam
   service worked.

## Not done
- A test with real Google Docs text.
- Installing on a clean PC; trying the Windows file dialogs by hand.
- Tamil typing in the new project's name and paste boxes. Some error messages are in English only.
- Index pages and tables. Adding a line above the first line of a page.
- Code signing. Mac.

## Open
- Name of the app.
- Windows only, or Mac too.
- Code signing (costs money; unsigned installers show a warning).
- Pictures for the Sarvam key steps (the words are in the app and the guide).
- Rights: what people may do with the text of books still in copyright.
