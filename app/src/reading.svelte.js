// The OCR run in progress. Kept here so it survives moving between screens.
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

export const reading = $state({ running: false, progress: null, error: '', finished: 0 })

// which program reads on this computer; remembered between runs
export const local = $state({ reader: localStorage.getItem('reader') || 'both' })
export function chooseReader(reader) {
  local.reader = reader
  localStorage.setItem('reader', reader)
}

listen('ocr-progress', (e) => (reading.progress = e.payload))

export async function readPages(first, last) {
  reading.running = true
  reading.progress = null
  reading.error = ''
  try {
    await invoke('ocr_run', { first, last, reader: local.reader })
  } catch (e) {
    reading.error = String(e)
  }
  reading.running = false
  reading.finished++ // screens watch this to load the new text
}

export const stopReading = () => invoke('ocr_stop')
