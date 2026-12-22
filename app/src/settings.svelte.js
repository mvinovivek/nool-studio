// The person's choices for the whole app, remembered between runs.
export const settings = $state({
  lang: localStorage.getItem('lang') || 'ta', // ta or en: the language of menus and messages
  stanza: Number(localStorage.getItem('stanza')) || 4, // lines per stanza last chosen when splitting
})

export function set(name, value) {
  settings[name] = value
  localStorage.setItem(name, value)
}

/** The Tamil or the English wording, as chosen in Settings. */
export const t = (ta, en) => (settings.lang === 'en' ? en : ta)
