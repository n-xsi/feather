// How things move in the app (src/ui/motion.rs), for the lyrics section.

/** A value pulled towards a target, with momentum. */
export interface Spring {
  x: number
  v: number
}

export const spring = (x = 0): Spring => ({ x, v: 0 })

/** Moves a spring towards `to` for `dt` seconds. Returns whether it's still moving. */
export function pull(s: Spring, to: number, stiffness: number, damping: number, dt: number) {
  // Small steps keep it stable when a frame took long.
  const steps = clamp(Math.ceil(dt / 0.004), 1, 60)
  const h = Math.min(dt, 0.24) / steps
  for (let i = 0; i < steps; i++) {
    s.v += (stiffness * (to - s.x) - damping * s.v) * h
    s.x += s.v * h
  }
  if (Math.abs(to - s.x) > 0.001 || Math.abs(s.v) > 0.01) return true
  s.x = to
  s.v = 0
  return false
}

export const clamp = (x: number, min: number, max: number) => Math.min(Math.max(x, min), max)

/** Part of the way (`t`, 0 to 1) from `a` to `b`. */
export const lerp = (a: number, b: number, t: number) => a + (b - a) * t

/** Eased from 0 to 1: slow at both ends. */
export function smooth(t: number) {
  const x = clamp(t, 0, 1)
  return x * x * (3 - 2 * x)
}

/** Whether the visitor asks for less motion. */
export const lessMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches
