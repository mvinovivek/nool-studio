# The look of the app

For devotees who are not technical, many of them older, reading Tamil for long stretches.
A quiet working tool: flat, well aligned, grass green. The tokens and shared styles are in `app/src/app.css`.

## Colour
One accent. `--accent` (#37791f) carries buttons and text on light ground with enough contrast; `--grass`
(#63b443) is for progress only. `--tint` and `--shell` are pale greens for surfaces.
Red, orange and yellow mean doubt and nothing else. A pale yellow is used for warnings.
Dark values follow the Windows setting. The scanned page stays white.

## Type
Plus Jakarta Sans for Latin, Noto Sans Tamil for Tamil, both bundled. Labels are in one language, English or
Tamil, as chosen in Settings. Body text is 16 px; the text being proofread has wide line spacing.
The exported PDF uses Noto Serif Tamil (see `export.rs`), not these.

## Shape
- One spacing scale in 4 px steps, one corner radius (8 px), one control height (2.75 rem).
- Flat panels divided by 1 px lines. No lifting or card shadows.
- A screen's main action is solid green.

## Icons
Phosphor (`phosphor-svelte`), one import per icon: `import Check from 'phosphor-svelte/lib/Check'`.
Regular weight; duotone for large decorative ones; fill for done and stop/play.

## Motion
Little, and only to show that something arrived or answered:
- a screen fades in;
- panels open and close (`slide`), lists close up when an item leaves (`flip`).

With Windows animations turned off, all of it is switched off (`motion.js` and the media query in `app.css`).
Text being proofread is never blurred or animated while being read.
