<script setup lang="ts">
// The app's own pages, switched like the app's tabs.
const pages: { id: string; tint: Tint; label: string; text: string; alt: string }[] = [
  {
    id: 'artist',
    tint: 'teal',
    label: 'Artists',
    text: 'Popular songs beside the latest release, then every album, single and appearance. All songs gathers every song across their releases, with a filter and sorting.',
    alt: 'An artist’s page: a wide banner with their photo and name, then popular songs beside the latest release',
  },
  {
    id: 'album',
    tint: 'gold',
    label: 'Albums',
    text: 'The release type, year, length and label, the tracklist, and more from the same artist underneath.',
    alt: 'An album’s page: the cover and its details above the tracklist',
  },
  {
    id: 'queue',
    tint: 'green',
    label: 'Queue',
    text: 'Everything that plays next, in order. Drag songs to reorder them, move songs from the playlist into your queue, skip or remove anything.',
    alt: 'The queue: the song that’s playing, the songs added to the queue, then the rest of the playlist',
  },
  {
    id: 'history',
    tint: 'grey',
    label: 'Recently played',
    text: 'Every song you’ve played, grouped by day, with the time and where you played it from. Searchable, and kept on your PC.',
    alt: 'Recently played: today’s and yesterday’s songs, each with the time it was played and the playlist it came from',
  },
  {
    id: 'library',
    tint: 'blue',
    label: 'Library',
    text: 'Playlists, albums and artists in one grid, or in a sidebar you can filter, sort, pin to and fold into a slim rail.',
    alt: 'The library: a grid of playlists and albums, with tabs, a filter and sorting above it',
  },
  {
    id: 'local',
    tint: 'rose',
    label: 'Local files',
    text: 'Point it at your music folders. MP3, FLAC, ALAC, AAC, OGG and WAV play in the same queue as Spotify songs, with their tags and cover art.',
    alt: 'Local files: two music folders and the songs found in them',
  },
]

const root = ref<HTMLElement | null>(null)
const tabs = ref<HTMLElement | null>(null)
const open = ref(0)
useTint(root, () => pages[open.value]!.tint)

// The line under the open tab, once it has been measured. Until then the tab draws its own.
const line = ref<{ x: number; w: number }>()
function measure() {
  const tab = tabs.value?.children[open.value] as HTMLElement | undefined
  if (tab) line.value = { x: tab.offsetLeft, w: tab.offsetWidth }
}
let resized: ResizeObserver | undefined
onMounted(() => {
  resized = new ResizeObserver(measure)
  resized.observe(tabs.value!.children[0]!)
})
onUnmounted(() => resized?.disconnect())

function show(i: number) {
  open.value = i
  measure()
  // On a phone the tabs scroll sideways: bring this one to the middle.
  const bar = tabs.value!
  const tab = bar.children[i] as HTMLElement
  bar.scrollTo({ left: tab.offsetLeft - (bar.clientWidth - tab.offsetWidth) / 2, behavior: 'smooth' })
}

// Arrow keys, Home and End move between the tabs.
function key(e: KeyboardEvent) {
  const last = pages.length - 1
  const to = { ArrowRight: open.value + 1, ArrowLeft: open.value - 1, Home: 0, End: last }[e.key]
  if (to === undefined) return
  e.preventDefault()
  show(to < 0 ? last : to > last ? 0 : to)
  ;(tabs.value!.children[open.value] as HTMLElement).focus()
}
</script>

<template>
  <section id="tour" ref="root" class="wrap section">
    <h2 class="sr">Tour of the app</h2>
    <div ref="tabs" class="tabs" role="tablist" aria-label="Pages of the app" @keydown="key">
      <button
        v-for="(p, i) in pages"
        :id="`tab-${p.id}`"
        :key="p.id"
        type="button"
        role="tab"
        :class="{ own: !line }"
        :aria-selected="open === i"
        aria-controls="tour-page"
        :tabindex="open === i ? 0 : -1"
        @click="show(i)"
      >
        {{ p.label }}
      </button>
      <span v-if="line" class="line" :style="{ translate: `${line.x}px`, width: `${line.w}px` }" />
    </div>

    <div id="tour-page" role="tabpanel" :aria-labelledby="`tab-${pages[open]!.id}`">
      <div class="texts">
        <p v-for="(p, i) in pages" :key="p.id" class="lede" :class="{ on: open === i }">{{ p.text }}</p>
      </div>
      <div class="pan">
        <div class="shots">
          <AppShot v-for="(p, i) in pages" :key="p.id" :name="p.id" :alt="p.alt" :class="{ on: open === i }" />
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.tabs {
  position: relative;
  display: flex;
  gap: 2rem;
}

.tabs button {
  position: relative;
  flex: none;
  padding: 0 0 0.6rem;
  border: 0;
  background: none;
  color: var(--faint);
  font: 650 clamp(1.25rem, 1rem + 1vw, 1.75rem) / 1.3 var(--font);
  letter-spacing: -0.018em;
  cursor: pointer;
  transition: color 0.25s var(--ease);
}

.tabs button:hover,
.tabs button[aria-selected='true'] {
  color: var(--text);
}

.tabs button.own[aria-selected='true']::after,
.line {
  content: '';
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 3px;
  border-radius: 2px;
  background: var(--text);
}

.line {
  transition:
    translate 0.35s var(--ease),
    width 0.35s var(--ease);
}

/* Every text and picture has the same place, so nothing moves when they change. */
.texts,
.shots {
  display: grid;
}

.texts p,
.shots img {
  grid-area: 1 / 1;
  opacity: 0;
  visibility: hidden;
}

.texts p {
  max-width: 68ch;
}

.texts p.on {
  opacity: 1;
  visibility: visible;
  transition: opacity 0.4s var(--ease);
}

.shots {
  aspect-ratio: 1440 / 900;
  margin-top: 2rem;
  border-radius: var(--r-panel);
  background: var(--frame);
  overflow: hidden;
}

.shots img {
  width: 100%;
  transition:
    opacity 0s 0.5s,
    visibility 0s 0.5s;
}

.shots img.on {
  z-index: 1;
  opacity: 1;
  visibility: visible;
  transition: opacity 0.5s var(--ease);
}

@media (max-width: 980px) {
  .tabs {
    gap: 1.5rem;
    margin-inline: calc(-1 * var(--gutter));
    padding-inline: var(--gutter);
    overflow-x: auto;
    scrollbar-width: none;
  }
}

@media (max-width: 640px) {
  .pan {
    margin-inline: calc(-1 * var(--gutter));
    padding-inline: var(--gutter);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .shots {
    width: 760px;
    margin-top: 1.5rem;
  }
}
</style>
