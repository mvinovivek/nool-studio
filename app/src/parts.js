/** The parts of a book: page ranges of `part_size`, with how many pages of each are checked. */
export function parts(project) {
  const checked = new Set(project.checked)
  const out = []
  for (let first = 1; first <= project.pages; first += project.part_size) {
    const last = Math.min(project.pages, first + project.part_size - 1)
    let done = 0
    for (let p = first; p <= last; p++) if (checked.has(p)) done++
    out.push({ number: out.length + 1, first, last, done, total: last - first + 1 })
  }
  return out
}
