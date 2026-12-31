/**
 * The page is grey. With another cover picked, it takes that cover's colours while the picture is
 * in view, as the app takes them from the cover that's playing. A tint is a cover's hue (a and b in
 * OKLab, shorter the greyer the cover is) and how colourful the cover is (0 to 1), as the app works
 * them out in src/ui/tint.rs. theme.css turns them into the page's tones.
 */
export const tints = {
  grey: [0, 0, 0],
  red: [0.893, 0.449, 1],
  gold: [0.335, 0.942, 1],
  green: [-0.984, 0.179, 1],
  blue: [-0.176, -0.551, 0.579],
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
  watch([inView, tint], ([now, t]) => setTint(now ? t : 'grey'))
  onUnmounted(() => {
    seen?.disconnect()
    setTint('grey')
  })
}
