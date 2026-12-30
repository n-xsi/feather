<script setup lang="ts">
// Ten seconds of the full-screen player, frame by frame from the app. It plays while it's in view.
const root = ref<HTMLElement | null>(null)
const film = ref<HTMLVideoElement | null>(null)
const playing = ref(false)
let stopped = false
let inView = false
let url = ''
let fetching: Promise<void> | undefined
useTint(root, () => 'red')

let seen: IntersectionObserver | undefined
onMounted(() => {
  // Those who ask for less motion get the still, and can start it themselves.
  stopped = matchMedia('(prefers-reduced-motion: reduce)').matches
  seen = new IntersectionObserver(
    (all) => {
      inView = all.at(-1)!.isIntersecting
      if (inView) play()
      else film.value?.pause()
    },
    { threshold: 0.3 },
  )
  seen.observe(film.value!)
})
onUnmounted(() => {
  seen?.disconnect()
  if (url) URL.revokeObjectURL(url)
})

// The website's host can't send a part of a file, and Safari won't play a video without that. So the
// film is fetched whole, the first time it's needed: AV1 where the device decodes it in hardware.
async function load() {
  const av1 = await navigator.mediaCapabilities
    ?.decodingInfo({
      type: 'file',
      video: {
        contentType: 'video/mp4; codecs="av01.0.09M.10"',
        width: 1920,
        height: 1080,
        bitrate: 500_000,
        framerate: 60,
      },
    })
    .catch(() => undefined)
  const file = await fetch(`/shots/lyrics${av1?.supported && av1.powerEfficient ? '-av1' : ''}.mp4`)
  if (!file.ok) throw new Error(`The film: ${file.status}`)
  url = URL.createObjectURL(await file.blob())
  if (film.value) film.value.src = url
}

async function play() {
  if (stopped) return
  try {
    await (fetching ??= load())
  } catch {
    fetching = undefined
    return
  }
  // It may have been stopped or scrolled away while it was loading.
  if (!stopped && inView) film.value?.play().catch(() => {})
}

function toggle() {
  stopped = playing.value
  if (stopped) film.value?.pause()
  else play()
}
</script>

<template>
  <section ref="root" class="section">
    <div class="wrap">
      <h2>Lyrics that follow the song</h2>
      <p class="lede">
        Word by word where they exist, from LRCLIB and Unison. In full screen, the cover’s colours move behind them and
        the controls get out of the way. Arabic, Hebrew and other right-to-left lyrics read the right way.
      </p>
    </div>
    <div class="screen">
      <video
        ref="film"
        muted
        loop
        playsinline
        poster="/shots/lyrics.webp"
        width="1920"
        height="1080"
        aria-label="The full-screen player: a song’s cover beside its lyrics, which light up word by word as they’re sung"
        @play="playing = true"
        @pause="playing = false"
      />
      <button type="button" :aria-label="playing ? 'Pause the film' : 'Play the film'" @click="toggle">
        <AppIcon :name="playing ? 'pause' : 'play'" />
      </button>
    </div>
  </section>
</template>

<style scoped>
/* Edge to edge, like the player itself. */
.screen {
  position: relative;
  margin-top: 2.5rem;
}

video {
  width: 100%;
  max-height: 88svh;
  aspect-ratio: 16 / 9;
  object-fit: cover;
  background: var(--frame);
}

button {
  position: absolute;
  right: var(--gutter);
  bottom: 1.5rem;
  display: grid;
  place-items: center;
  width: 2.75rem;
  height: 2.75rem;
  padding: 0;
  border: 0;
  border-radius: var(--r-ctrl);
  background: rgb(255 255 255 / 0.12);
  color: #fff;
  font-size: 1rem;
  cursor: pointer;
  transition: background-color 0.2s var(--ease);
}

button:hover {
  background: rgb(255 255 255 / 0.22);
}

/* On a phone, the lyrics' half of the picture. */
@media (max-width: 640px) {
  .screen {
    margin-top: 1.75rem;
  }
  video {
    aspect-ratio: 1;
    object-position: 100% 50%;
  }
  button {
    bottom: 1rem;
  }
}
</style>
