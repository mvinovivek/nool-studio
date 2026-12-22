// Tamil from English letters, by sound: amma, nandri, thamizh. Which of ன ண ந or a long vowel was meant
// is often unclear from the sound; the word list settles that afterwards (see typing.rs).
const vowels = [
  // longest first: [typed, on its own, after a consonant]
  ['aa', 'ஆ', 'ா'], ['ai', 'ஐ', 'ை'], ['au', 'ஔ', 'ௌ'], ['ae', 'ஏ', 'ே'], ['ee', 'ஈ', 'ீ'], ['ii', 'ஈ', 'ீ'],
  ['oo', 'ஊ', 'ூ'], ['uu', 'ஊ', 'ூ'], ['oa', 'ஓ', 'ோ'], ['A', 'ஆ', 'ா'], ['I', 'ஈ', 'ீ'], ['U', 'ஊ', 'ூ'],
  ['E', 'ஏ', 'ே'], ['O', 'ஓ', 'ோ'], ['a', 'அ', ''], ['i', 'இ', 'ி'], ['u', 'உ', 'ு'], ['e', 'எ', 'ெ'], ['o', 'ஒ', 'ொ'],
]
const consonants = [
  ['n-', 'ந'], ['ksh', 'க்ஷ'], ['ndh', 'ந்த'], ['nth', 'ந்த'], ['ndr', 'ன்ற'], ['ng', 'ங்க'], ['nj', 'ஞ்ச'], ['ny', 'ஞ'], ['nd', 'ண்ட'],
  ['nr', 'ன்ற'], ['tr', 'ற்ற'], ['th', 'த'], ['dh', 'த'], ['ch', 'ச'], ['sh', 'ஷ'], ['zh', 'ழ'],
  ['k', 'க'], ['g', 'க'], ['c', 'ச'], ['s', 'ச'], ['S', 'ஸ'], ['j', 'ஜ'], ['t', 'ட'], ['T', 'ட'], ['d', 'ட'], ['D', 'ட'],
  ['N', 'ண'], ['n', 'ன'], ['p', 'ப'], ['b', 'ப'], ['f', 'ப'], ['m', 'ம'], ['y', 'ய'], ['r', 'ர'], ['R', 'ற'],
  ['l', 'ல'], ['L', 'ள'], ['z', 'ழ'], ['v', 'வ'], ['w', 'வ'], ['h', 'ஹ'], ['x', 'க்ஷ'],
]
// capitals with a meaning of their own; any other capital (Amma) reads as the small letter
const meant = new Set(['A', 'I', 'U', 'E', 'O', 'N', 'L', 'R', 'S', 'T', 'D'])
const pulli = '்'

export function toTamil(typed) {
  // a capital at the start of a longer word is just how English is written
  const s = [...typed].map((c, i) => (meant.has(c) && !(i === 0 && /^.[a-z]/.test(typed)) ? c : c.toLowerCase())).join('')
  if (/^s(h?)ri$/.test(s) || s === 'sree' || s === 'shree') return 'ஸ்ரீ'
  let out = ''
  let open = false // the last thing written was a consonant still waiting for its vowel
  for (let i = 0; i < s.length; ) {
    if (s[i] === '_') {
      // keeps two letters apart: n_g is not ங்க
      out += open ? pulli : ''
      open = false
      i += 1
      continue
    }
    const v = vowels.find(([t]) => s.startsWith(t, i))
    if (v) {
      out += open ? v[2] : v[1]
      open = false
      i += v[0].length
      continue
    }
    let c = consonants.find(([t]) => s.startsWith(t, i))
    if (!c) {
      out += (open ? pulli : '') + (s[i] === 'q' ? 'ஃ' : s[i])
      open = false
      i += 1
      continue
    }
    let [t, letters] = c
    // ங்க and ஞ்ச only between vowels; alone or at the start they are the nasal itself
    if (t === 'ng' && !vowels.some(([w]) => s.startsWith(w, i + 2))) letters = 'ங'
    if (t === 'nj' && (i === 0 || !vowels.some(([w]) => s.startsWith(w, i + 2)))) letters = 'ஞ'
    if (t === 'n' && i === 0) letters = 'ந'
    out += (open ? pulli : '') + letters
    open = true
    i += t.length
  }
  return out + (open ? pulli : '')
}
