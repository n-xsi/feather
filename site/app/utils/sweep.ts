// How the light moves through the words of a line as they're sung, as in the app (src/ui/lyrics/sweep.rs).

/** The light's edge is this wide, in text sizes, and the wave that lifts the text this long. */
export const SOFT = 1.5
export const WAVE = 4

/** A moment in ms since the first word, and how far the singing is by then, in px. */
type Knot = [t: number, x: number]

/**
 * One smooth curve through the times of all the words, so the light flows on from word to word instead of
 * setting off and stopping at each. `ends` is where each word ends along the line, for text of size `em`.
 * The function it returns says how far the light is, a time in ms after the first word.
 */
export function sweepOf(words: Word[], ends: number[], em: number) {
  const first = words[0]!.start
  const total = ends.at(-1)!
  // It comes in from before the first word, and goes on past the last.
  const knots: Knot[] = [
    [-300, (-em * SOFT) / 2],
    [0, 0],
  ]
  const add = (t: number, x: number) => knots.push([Math.max(t, knots.at(-1)![0] + 20), x])
  words.slice(1).forEach((w, i) => add(w.start - first, ends[i]!))
  const over = words.at(-1)!.end - first
  add(over, total + em * SOFT * 0.4)
  add(over + 600, total + em * WAVE)
  const speeds = speedsAt(knots)

  // The unevenness of quick syllables is taken out.
  const around = [-90, -60, -30, 0, 30, 60, 90]
  return (t: number) => around.reduce((sum, d) => sum + curve(knots, speeds, t + d), 0) / around.length
}

function curve(knots: Knot[], speeds: number[], t: number) {
  const i = knots.findIndex((k) => k[0] > t)
  if (i < 0) return knots.at(-1)![1]
  if (i === 0) return knots[0]![1]
  const [t0, x0] = knots[i - 1]!
  const [t1, x1] = knots[i]!
  const h = t1 - t0
  const u = (t - t0) / h
  const [u2, u3] = [u * u, u * u * u]
  return (
    (2 * u3 - 3 * u2 + 1) * x0 +
    (u3 - 2 * u2 + u) * h * speeds[i - 1]! +
    (3 * u2 - 2 * u3) * x1 +
    (u3 - u2) * h * speeds[i]!
  )
}

/** Speeds at the knots that keep the curve from ever running backwards or past one. */
function speedsAt(knots: Knot[]) {
  return knots.map(([t, x], i) => {
    const [before, after] = [knots[i - 1], knots[i + 1]]
    if (!before || !after) return 0
    const [h0, h1] = [t - before[0], after[0] - t]
    const [a, b] = [(x - before[1]) / h0, (after[1] - x) / h1]
    if (a <= 0 || b <= 0) return 0
    const [wa, wb] = [2 * h1 + h0, h1 + 2 * h0]
    return (wa + wb) / (wa / a + wb / b)
  })
}
