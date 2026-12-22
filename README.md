# nool-studio (working name)

A Windows desktop app (Rust + Tauri) to proofread and typeset scanned Tamil books, for people who are not technical.

- Projects, one folder per book, worked in parts of a few pages.
- Reading with the person's Sarvam key plus PaddleOCR on the computer, or checking text the person already has.
- Doubtful words marked, with suggestions, undo and group decisions.
- PDF, Word and plain text export; backup and restore.

**Do not give the installer to others yet:** it contains word lists with no stated licence.

## Licence
The code in this repository is under the Apache License 2.0 (`LICENSE`). What the build downloads or generates
(OCR models, fonts, PDFium, Typst, word lists and so on) keeps its own terms; see the licence table in `docs/plan.md`.

## Documents
| File | For |
|---|---|
| `docs/user-guide.md` | Devotees using the app |
| `docs/development.md` | Building, testing, checks before release |
| `docs/architecture.md` | How the code and the project folder are laid out |
| `docs/design.md` | Colours, type, icons, motion |
| `docs/plan.md` | Why it was built, trial results, licences, what is left |

## Layout
    app/       the application (src: screens, src-tauri: Rust)
    docs/
    trials/    feasibility checks made before building

## Quick start
In Git Bash, with Rust (MSVC), Node and pnpm installed:

    cd app
    sh scripts/fetch-runtime.sh
    python scripts/build-wordlist.py <murugavel-ocr>
    pnpm install
    pnpm tauri dev

## Trials
`trials/` holds feasibility checks (results in `docs/plan.md`). They read data from a sibling `murugavel-ocr` checkout.
Set `PYTHONUTF8=1` first.

    <murugavel-ocr>\.venv\Scripts\python.exe trials\ocr\flag_recall.py <murugavel-ocr> <book folder name>
    python trials\typst\make.py <murugavel-ocr>\work\<book>
    cd trials\morph; cargo build --release; <murugavel-ocr venv python> compare.py <murugavel-ocr>

Rust OCR: put the two official ONNX model folders (see `docs/plan.md`) in one folder, then

    cd trials\paddle; cargo build --release
    target\release\paddle.exe <model folder> <page png folder> <out folder>
