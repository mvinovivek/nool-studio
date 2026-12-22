# The look of the app

For devotees who are not technical, many of them older, reading Tamil for long stretches:
light, calm, spacious, grass green. The tokens and shared styles are in `app/src/app.css`.

## Colour
One accent. `--accent` (#37791f) carries buttons and text on light ground with enough contrast; `--grass`
(#63b443) is for progress only. `--tint` and `--shell` are pale greens for surfaces.
Red, orange and yellow mean doubt and nothing else. A pale yellow is used for warnings.
Dark values follow the Windows setting. The scanned page stays white.

## Type
Plus Jakarta Sans for Latin, Noto Sans Tamil for Tamil, both bundled. Tamil comes first in every label with
English smaller under it. Body text is 17 px; the text being proofread has wide line spacing.
The exported PDF uses Noto Serif Tamil (see `export.rs`), not these.

## Shape
- Controls are pills. Cards are a plate in a tray (`.tray` > `.plate`), radius 1.6 rem.
- A screen's main action is green and carries its arrow in a circle (`.go`, `.orb`).

## Icons
Phosphor (`phosphor-svelte`), one import per icon: `import Check from 'phosphor-svelte/lib/Check'`.
Regular weight; duotone for large decorative ones; fill for done and stop/play.

## Motion
One curve, `--ease`. Motion shows arrival or answers an action:
- a screen fades up, its cards one after another (`.rise`, delay from `--i`);
- panels open and close (`slide`), lists close up when an item leaves (`flip`);
- buttons press in; cards lift under the pointer;
- the ring and bars fill; the box on the scan glides to the next line.

With Windows animations turned off, all of it is switched off (`motion.js` and the media query in `app.css`).
Text being proofread is never blurred or animated while being read.
