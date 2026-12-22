// What a line can be. The names are the ones review.rs accepts.
import { t } from './settings.svelte.js'

const names = [
  ['prose', 'உரைநடை', 'Text'], ['verse', 'பாடல்', 'Verse'], ['gloss', 'உரை விளக்கம்', 'Commentary'], ['anvaya', 'அந்வயம்', 'Word order'],
  ['quote', 'மேற்கோள்', 'Quotation'], ['source', 'மூலம்', 'Source'], ['heading', 'தலைப்பு', 'Heading'], ['footnote', 'அடிக்குறிப்பு', 'Footnote'],
  ['header', 'பக்கத் தலைப்பு', 'Page header'], ['page_number', 'பக்க எண்', 'Page number'], ['noise', 'தேவையில்லை', 'Not text'],
]

export const roleName = (role) => {
  const [, ta, en] = names.find(([v]) => v === (role || 'prose')) ?? names[0]
  return t(ta, en)
}
export const roles = () => names.map(([value]) => [value, roleName(value)])
