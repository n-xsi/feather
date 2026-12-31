/** How much larger the current line is than the others. */
const GROW = 1.08
/** Where it sits, from the top of the sheet. */
const PIN = 0.36
/** Lines light up a little before they're sung (ms), to have moved into place by then. */
const LEAD = 250
/** The line it opens on. After the last one, the song starts over. */
const OPENING = 2

interface Row {
  el: HTMLElement
  /** Its words, and where each is along the line. */
  words: (Word & { el: HTMLElement; x: number; width: number })[]
  /** Where the page puts it, and how high it is there. */
  top: number
  height: number
  /** How far the light is, a time after its first word. */
  light: (t: number) => number
  /** Its place in the sheet, where that's heading, and how long until it may set off (seconds). */
  y: Spring
  goal: number
  wait: number
  /** 1 while it's sung, and 1 while it's pointed at. */
  act: Spring
  near: Spring
}

/**
 * The app's lyrics (src/ui/lyrics), with the page's own elements: `list` has one for each line, with one of
 * class "word" for each word. The rows follow the song on springs, and light runs through the words of the
 * one being sung. Lengths are in px, times in ms.
 */
export function useLyricSheet(list: Ref<HTMLElement | null>, lines: Word[][]) {
  /** The current line, and the one pointed at (-1 for none). */
  const now = ref(OPENING)
  const pointed = ref(-1)
  const calm = lessMotion()
  const from = lines[0]![0]!.start - 1500
  const to = lines.at(-1)!.at(-1)!.end + 2500
  /** Where the song is. */
  let clock = lines[OPENING]![0]!.start
  let rows: Row[] = []
  let size = 0
  let height = 0

  /** Measures the lines and puts them in their places. To be called when their size may have changed. */
  function place() {
    const el = list.value!
    size = parseFloat(getComputedStyle(el).fontSize)
    height = el.parentElement!.clientHeight
    rows = lines.map((line, i) => rowOf(el.children[i] as HTMLElement, line, rows[i]))
    arrange()
  }

  function rowOf(el: HTMLElement, line: Word[], old?: Row): Row {
    const em = size * GROW
    const spans = el.querySelectorAll<HTMLElement>('.word')
    let x = 0
    const words = line.map((w, i) => {
      const word = { ...w, el: spans[i]!, x, width: spans[i]!.offsetWidth }
      x += word.width + em * 0.25
      return word
    })
    const ends = words.map((_, i) => words[i + 1]?.x ?? x)
    const { y, act, near } = old ?? { y: spring(), act: spring(), near: spring() }
    const [top, height] = [el.offsetTop, el.offsetHeight]
    return { el, words, top, height, light: sweepOf(line, ends, em), y, act, near, goal: 0, wait: 0 }
  }

  /** Goes on by `dt` seconds. Returns whether something is still on its way to its place. */
  function step(dt: number, playing: boolean) {
    if (playing) clock += dt * 1000
    if (clock <= to) return arrange(calm ? undefined : dt)
    clock = from
    return arrange()
  }

  function jump(line: number) {
    clock = lines[line]![0]!.start
  }

  /** Moves the rows for `dt` seconds. Without it, they're in their places at once. */
  function arrange(dt?: number) {
    let busy = false
    const follow = (s: Spring, to: number, stiffness: number, damping: number) => {
      if (dt === undefined) Object.assign(s, spring(to))
      else if (pull(s, to, stiffness, damping, dt)) busy = true
    }

    const sung = lines.findLastIndex((line) => line[0]!.start <= clock + LEAD)
    const current = Math.max(0, sung)
    const moved = current !== now.value
    now.value = current

    // How lit each row is gives its size, and the sizes give the places.
    let top = 0
    const places = rows.map((r, i) => {
      follow(r.act, i === current ? 1 : 0, 150, 25)
      follow(r.near, i === pointed.value ? 1 : 0, 150, 25)
      const scale = lerp(1 / GROW, 1, r.act.x)
      const place = { scale, top, height: r.height * scale + size * 0.62 }
      top += place.height
      return place
    })
    const pin = places[current]!
    const shift = height * PIN - pin.top - pin.height / 2

    rows.forEach((r, i) => {
      const place = places[i]!
      // Lower rows set off a moment later.
      if (moved) r.wait = clamp(i - current + 1, 0, 7) * 0.04
      r.wait = dt === undefined ? 0 : r.wait - dt
      if (r.wait <= 0) r.goal = Math.round(place.top + shift)
      else busy = true
      follow(r.y, r.goal, 180, 24)
      paint(r, place.scale, place.height, i < current)
    })
    list.value!.style.opacity = smooth(Math.min(clock - from, to - clock) / 900).toFixed(3)
    return busy
  }

  /** Rows further from the current one are dimmer and more blurred, and those already sung dimmer than the rest. */
  function paint(r: Row, scale: number, h: number, sung: boolean) {
    const act = clamp(r.act.x, 0, 1)
    const away = Math.max(Math.abs(r.y.x + h / 2 - height * PIN) - size * 0.6, 0) / (size * 1.9)
    const rest = sung ? Math.max(0.42 - 0.035 * away, 0.14) : Math.max(0.58 - 0.04 * away, 0.2)
    const blur = Math.min(away ** 0.6 * 0.95, 3) * (1 - act) * (1 - r.near.x)
    const { style } = r.el
    style.transform = `translateY(${(r.y.x - r.top).toFixed(2)}px) scale(${scale.toFixed(4)})`
    style.opacity = lerp(lerp(rest, 0.8, r.near.x), 1, act).toFixed(3)
    style.filter = blur > 0.02 ? `blur(${(blur * 0.04 * size).toFixed(2)}px)` : 'none'
    light(r, act, clock + 60)
  }

  function light(r: Row, act: number, clock: number) {
    const em = size * GROW
    const front = r.light(clock - r.words[0]!.start)
    r.el.style.setProperty('--unsung', lerp(1, 0.4, act).toFixed(3))
    for (const w of r.words) {
      // In a pause the light waits between two words: the one before still lights up fully, and the one after
      // stays dark until it's about to be sung.
      const done = smooth((clock - w.end) / 260)
      const due = smooth((clock - w.start) / 260 + 1)
      const edge = front - w.x + ((done + due - 1) * em * SOFT) / 2
      const up = act * smooth((front - w.x - w.width / 2) / (em * WAVE) + 0.15)
      w.el.style.setProperty('--light', `${edge.toFixed(1)}px`)
      w.el.style.setProperty('--up', up.toFixed(3))
    }
  }

  return { now, pointed, place, step, jump }
}
