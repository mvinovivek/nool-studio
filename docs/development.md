# Working on the app

## Build (Windows)
Needs Rust 1.89 or newer (MSVC), Node and pnpm. In Git Bash:

    cd app
    sh scripts/fetch-runtime.sh                        # PDFium, OCR models, Typst, fonts, Windows DLLs
    python scripts/build-wordlist.py <murugavel-ocr>   # word list and morphology models
    python scripts/copy-tesseract.py <Tesseract folder> <tessdata folder>   # second reader; needs objdump
    pnpm install
    pnpm tauri dev      # run
    pnpm tauri build    # installer in src-tauri/target/release/bundle/nsis/

`src-tauri/resources/` is fetched or generated and is not in git.

Versions held back on purpose:
- JavaScript Tauri packages match the Rust crates (2.11), which Rust 1.89 can build.
- `ort` is pinned to 2.0.0-rc.10; newer needs Rust 1.92.

## Test
    cd app/src-tauri
    NOOL_TEST_PDF=<a PDF with 4 pages> NOOL_TEST_MD=<folder with p0101.md ...> cargo test --release

The tests were written against pages 101 onwards of `murugavel-ocr` volume 4. They call no paid service:
Sarvam is replaced by a fake server and cached text. `parity_dump` is ignored by default; it writes what the Rust
checks say (`NOOL_PARITY=<folder>`) for comparison with the Python checks.

## Check the screens
The tests do not cover the window. To drive the release app from a script, start it with

    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333

and connect with `playwright-core` (`chromium.connectOverCDP('http://127.0.0.1:9333')`). Look at every screen
in light and dark, at 1280 x 850 and 900 x 650, and check the console is empty.
Windows file dialogs cannot be driven this way; call the command behind them
(`window.__TAURI_INTERNALS__.invoke`) and try the dialogs by hand.

## Before giving the installer to anyone
- [ ] Any new word source checked, then credited in `credits.md` and `Credits.svelte`.
- [ ] Read Microsoft's redistribution terms for the shipped DLLs.
- [ ] Read the licences of the libraries shipped with Tesseract (`resources/tesseract`, some are LGPL) and add their notices.
- [ ] One real run with a Sarvam key, including saving the key.
- [ ] Install on a PC without development tools; read, check, export, back up, restore.
- [ ] Try every file dialog by hand.
- [ ] One trial with real Google Docs text.
