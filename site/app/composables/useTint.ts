/**
 * The page takes its colours from the picture in view, as the app takes them from the cover that's
 * playing. A tint is a cover's hue (a and b in OKLab, shorter the greyer the cover is) and how
 * colourful the cover is (0 to 1), as the app works them out in src/ui/tint.rs. main.css turns
 * them into the page's tones.
 */
export const tints = {
  red: [0.783, 0.621, 1],
  gold: [0.265, 0.964, 1],
  green: [-0.608, 0.794, 1],
  blue: [-0.651, -0.759, 1],
  teal: [-0.742, -0.13, 0.753],
  rose: [0.875, 0.484, 1],
  grey: [0, 0, 0],
} as const

export type Tint = keyof typeof tints

function setTint(tint: Tint) {
  const [a, b, k] = tints[tint]
  const { style } = document.documentElement
  style.setProperty('--a', String(a))
  style.setProperty('--b', String(b))
  style.setProperty('--k', String(k))
  const bar = document.querySelector('meta[name="theme-color"]')
  bar?.setAttribute('content', `oklab(0.24 ${(a * 0.018).toFixed(4)} ${(b * 0.018).toFixed(4)})`)
}

/** Gives the page `tint` while `el` is across the middle of the window. */
export function useTint(el: Ref<HTMLElement | null>, tint: () => Tint) {
  const inView = ref(false)
  let seen: IntersectionObserver | undefined
  onMounted(() => {
    seen = new IntersectionObserver((all) => (inView.value = all.at(-1)!.isIntersecting), {
      rootMargin: '-50% 0px -50% 0px',
    })
    seen.observe(el.value!)
  })
  onUnmounted(() => seen?.disconnect())
  watch([inView, tint], ([now, t]) => {
    if (now) setTint(t)
  })
}
