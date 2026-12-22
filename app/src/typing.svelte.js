// Whether English letters turn into Tamil in the boxes, and which choice this person made for a spelling;
// both remembered between runs.
export const typing = $state({ tamil: localStorage.getItem('tamil-typing') !== 'off' })

export function setTamil(on) {
  typing.tamil = on
  localStorage.setItem('tamil-typing', on ? 'on' : 'off')
}

const KEY = 'typed-choices'
const chosen = new Map(JSON.parse(localStorage.getItem(KEY) ?? '[]'))

export const preferred = (latin) => chosen.get(latin)

export function prefer(latin, word) {
  chosen.delete(latin)
  if (word) chosen.set(latin, word)
  while (chosen.size > 500) chosen.delete(chosen.keys().next().value)
  localStorage.setItem(KEY, JSON.stringify([...chosen]))
}

// which side of the review screen is open: correcting words, or arranging lines
export const pane = $state({ mode: 'correct' })
