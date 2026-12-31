export interface Word {
  text: string
  /** When it's sung, in ms. */
  start: number
  end: number
}

/** A song's lines from LRCLIB, with a time for each word. */
export async function fetchLyrics(id: number) {
  const { lyricsfile } = await $fetch<{ lyricsfile: string }>(`https://lrclib.net/api/get/${id}`)
  const lines = parseLyrics(lyricsfile)
  if (!lines.length) throw new Error('No word times')
  return lines
}

/** Reads LRCLIB's own format. It's YAML, but always laid out the same way. */
function parseLyrics(file: string): Word[][] {
  const lines = file.split(/^- text:/m).slice(1)
  return lines.map((line) => {
    const end = Number(line.match(/^ {2}end_ms: (\d+)/m)?.[1])
    const words = [...line.matchAll(/^ {2}- text: (.*)\n {4}start_ms: (\d+)/gm)]
    const starts = words.map(([, , ms]) => Number(ms))
    // A word lasts until the next one.
    return words.map(([, text], i) => ({ text: plain(text!), start: starts[i]!, end: starts[i + 1] ?? end }))
  })
}

/** A word without YAML's quotes and the space after it, and with a proper apostrophe. */
function plain(text: string) {
  if (text.startsWith('"')) text = JSON.parse(text)
  else if (text.startsWith("'")) text = text.slice(1, -1).replaceAll("''", "'")
  return text.trim().replaceAll("'", '’')
}
