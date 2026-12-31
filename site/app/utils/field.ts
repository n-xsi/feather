// What's behind the app's full-screen player (src/ui/stage/field.rs): soft blobs of the cover's colours,
// drifting slowly over a dark tint of it.

/** Each blob wanders on its own slow loop. */
const PATHS = [
  [0.13, 0.1, 0, 1.3],
  [0.11, 0.15, 2.1, 0.4],
  [0.09, 0.12, 4.2, 3.3],
  [0.15, 0.08, 5.4, 2.2],
] as const

/**
 * Paints the field as it is after `t` seconds. The canvas can be tiny: stretched over a place of `aspect`
 * (its width by its height), the browser makes it smooth.
 */
export function paintField(canvas: HTMLCanvasElement, palette: number[][], aspect: number, t: number) {
  const { width, height } = canvas
  const c = canvas.getContext('2d')!
  const image = c.createImageData(width, height)
  const blobs = PATHS.map(([sx, sy, px, py], i) => ({
    x: 0.5 + 0.45 * Math.sin(t * sx + px),
    y: 0.5 + 0.45 * Math.cos(t * sy + py),
    r: i ? 0.4 : 0.5,
    color: palette[i]!,
  }))
  for (let j = 0, at = 0; j < height; j++) {
    for (let i = 0; i < width; i++) {
      const x = i / (width - 1)
      const y = j / (height - 1)
      const sum = [0, 0, 0]
      let total = 0
      for (const b of blobs) {
        const w = Math.exp(-(((x - b.x) * aspect) ** 2 + (y - b.y) ** 2) / b.r ** 2)
        b.color.forEach((v, k) => (sum[k]! += v * w))
        total += w
      }
      // Darker towards the edges and overall, so white text stays readable.
      const shade = 1 - ((x - 0.5) ** 2 + (y - 0.5) ** 2)
      for (let k = 0; k < 3; k++) {
        const base = palette[0]![k]! * 0.12 * (1 - Math.min(total, 1))
        image.data[at++] = (base + (sum[k]! / Math.max(total, 1)) * 0.55) * shade * 255
      }
      image.data[at++] = 255
    }
  }
  c.putImageData(image, 0, 0)
}
