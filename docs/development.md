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

To see what a real scan becomes, without paying (a Word file stands in for Sarvam's text):

    NOOL_SCAN=<pdf> NOOL_SCAN_TEXT=<docx> NOOL_OUT=<empty folder> cargo test --release read_scan -- --ignored --nocapture

Delete `scan/review` in that folder and run again to compare after a change; the slow reading is kept.

## Check the screens
The tests do not cover the window. To drive the release app from a script, start it with

    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333

and connect with `playwright-core` (`chromium.connectOverCDP('http://127.0.0.1:9333')`). Look at every screen
in light and dark, at 1280 x 850 and 900 x 650, and check the console is empty.
Windows file dialogs cannot be driven this way; call the command behind them
(`window.__TAURI_INTERNALS__.invoke`) and try the dialogs by hand.

## Release
The installer is published by hand as a GitHub release. Build it with the build machine's paths left out, or the
program carries the Windows account name (Git Bash, from `app/`, with your own two paths):

    export CARGO_ENCODED_RUSTFLAGS="$(printf -- '--remap-path-prefix=%s=~\x1f--remap-path-prefix=%s=.' '<home folder>' '<repository folder>')"
    pnpm tauri build
    grep -a -i -c '<account name>' src-tauri/target/release/nool-studio.exe    # must print 0

Then copy the installer, name it `Nool.Studio_<version>_x64-setup.exe`, and publish it with `third-party.txt`
(update that file when a shipped library changes):

    gh release create v<version> --prerelease --notes-file <notes> <installer> docs/third-party.txt

## Before handing the installer out widely
- [ ] Any new word source checked, then credited in `credits.md` and `Credits.svelte`.
- [ ] Read Microsoft's redistribution terms for the shipped DLLs.
- [ ] Have the licence list for the Tesseract libraries (`third-party.txt`) checked; some are LGPL or GPL.
      It is published beside the installer but not yet installed with the app.
- [x] One real run with a Sarvam key, including saving the key (2026-12-22).
- [ ] Install on a PC without development tools; read, check, export, back up, restore.
- [ ] Try every file dialog by hand.
- [ ] One trial with real Google Docs text.
- [ ] Code signing, so Windows does not warn.
