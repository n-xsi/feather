<script setup lang="ts">
// The app's full-screen player in small, and live: the same lyrics, motion and drifting colours. It has no sound.
import { song } from '~/data/song'
import type LyricSheet from './LyricSheet.vue'

const stage = ref<HTMLElement | null>(null)
const canvas = ref<HTMLCanvasElement | null>(null)
const sheet = ref<InstanceType<typeof LyricSheet> | null>(null)

const lines = shallowRef<Word[][]>()
const failed = ref(false)
async function load() {
  failed.value = false
  try {
    lines.value = (await fetchLyrics(song.lrclib)).slice(...song.lines)
  } catch {
    failed.value = true
  }
}

// It plays while it's in view, unless someone paused it or asks for less motion.
const wanted = ref(false)
const inView = ref(false)
const playing = computed(() => wanted.value && inView.value)
watch(playing, run)

function play() {
  wanted.value = true
  run()
}

let request = 0
let last = 0
function run() {
  if (request) return
  last = performance.now()
  request = requestAnimationFrame(frame)
}

function frame(time: number) {
  const dt = clamp((time - last) / 1000, 0, 0.1)
  last = time
  if (playing.value && !calm) paintColours((drift += dt))
  const moving = sheet.value?.step(dt, playing.value)
  request = playing.value || moving ? requestAnimationFrame(frame) : 0
}

let calm = false
/** How long the colours have been drifting (seconds). */
let drift = 0
let aspect = 1
function paintColours(t: number) {
  paintField(canvas.value!, song.palette, aspect, t)
}

const observers: { disconnect(): void }[] = []
onMounted(() => {
  calm = lessMotion()
  wanted.value = !calm
  const sized = new ResizeObserver(([e]) => {
    aspect = e!.contentRect.width / e!.contentRect.height
    paintColours(drift)
  })
  const seen = new IntersectionObserver((all) => (inView.value = all.at(-1)!.isIntersecting), { threshold: 0.25 })
  // The words are asked for once they're less than a screen away.
  const near = new IntersectionObserver(
    (all) => {
      if (!all.at(-1)!.isIntersecting) return
      near.disconnect()
      load()
    },
    { rootMargin: '100%' },
  )
  for (const o of [sized, seen, near]) {
    o.observe(stage.value!)
    observers.push(o)
  }
})
onUnmounted(() => {
  observers.forEach((o) => o.disconnect())
  cancelAnimationFrame(request)
})
</script>

<template>
  <div
    ref="stage"
    class="stage"
    role="group"
    :aria-label="`${song.title} by ${song.artist}, with lyrics`"
    data-nosnippet
  >
    <canvas ref="canvas" width="64" height="36" aria-hidden="true" />
    <div class="song">
      <img src="/shots/cover-lyrics.webp" width="640" height="640" loading="lazy" :alt="`The cover of ${song.title}`" />
      <div>
        <p class="title">{{ song.title }}</p>
        <p class="artist">{{ song.artist }}</p>
      </div>
      <button type="button" class="play" :aria-label="wanted ? 'Pause' : 'Play'" @click="wanted = !wanted">
        <AppIcon :name="wanted ? 'pause' : 'play'" />
      </button>
    </div>
    <div class="words">
      <LyricSheet v-if="lines" ref="sheet" :lines="lines" @play="play" @wake="run" />
      <p v-else-if="failed" class="failed">
        The lyrics didn’t load.
        <button type="button" class="btn" @click="load">Try again</button>
      </p>
    </div>
  </div>
</template>

<style scoped>
.stage {
  position: relative;
  display: grid;
  grid-template: minmax(0, 1fr) / 44fr 56fr;
  height: clamp(24rem, 38vw, 28.5rem);
  border-radius: var(--r-panel);
  background: var(--frame);
  color: #fff;
  overflow: clip;
  isolation: isolate;
}

canvas {
  position: absolute;
  z-index: -1;
  width: 100%;
  height: 100%;
}

.song {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 1.2rem 1rem;
  place-self: center;
  width: min(68%, 17.5rem);
}

.song img {
  grid-column: 1 / -1;
  width: 100%;
  border-radius: var(--r-ctrl);
  box-shadow: 0 16px 48px rgb(0 0 0 / 0.5);
}

.title {
  font-size: 1.25rem;
  font-weight: 700;
  line-height: 1.25;
  letter-spacing: -0.015em;
}

.artist {
  color: rgb(255 255 255 / 0.75);
  font-weight: 500;
}

.play {
  display: grid;
  place-items: center;
  width: 2.6rem;
  height: 2.6rem;
  padding: 0;
  border: 0;
  border-radius: var(--r-ctrl);
  background: rgb(255 255 255 / 0.12);
  color: inherit;
  font-size: 1rem;
  cursor: pointer;
  transition:
    background-color 0.2s var(--ease),
    scale 0.2s var(--ease);
}

.play:hover {
  background: rgb(255 255 255 / 0.22);
}

.play:active {
  scale: 0.96;
}

.words {
  padding: 0 3rem 0 1rem;
}

.failed {
  display: grid;
  gap: 0.8rem;
  align-content: center;
  justify-items: start;
  height: 100%;
}

/* On a phone the song goes above its lyrics. */
@media (max-width: 760px) {
  .stage {
    grid-template: auto minmax(0, 1fr) / minmax(0, 1fr);
    height: 30rem;
  }
  .song {
    grid-template-columns: 3.5rem minmax(0, 1fr) auto;
    width: 100%;
    padding: 1.1rem 1.1rem 0;
  }
  .song img {
    grid-column: auto;
    border-radius: 8px;
    box-shadow: none;
  }
  .title {
    font-size: 1.1rem;
  }
  .words {
    padding: 0 1.1rem;
  }
}
</style>
