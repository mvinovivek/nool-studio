// Whether English letters turn into Tamil in the boxes; remembered between runs.
export const typing = $state({ tamil: localStorage.getItem('tamil-typing') !== 'off' })

export function setTamil(on) {
  typing.tamil = on
  localStorage.setItem('tamil-typing', on ? 'on' : 'off')
}
