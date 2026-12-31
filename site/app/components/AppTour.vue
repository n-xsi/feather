<script setup lang="ts">
// The app's own pages, switched like the app's tabs.
const pages: { id: string; label: string; text: string; alt: string }[] = [
  {
    id: 'artist',
    label: 'Artists',
    text: 'Popular songs beside the latest release, then every album, single and appearance. All songs gathers every song across their releases, with a filter and sorting.',
    alt: 'An artist’s page: a wide banner with their photo and name, then popular songs beside the latest release',
  },
  {
    id: 'album',
    label: 'Albums',
    text: 'The release type, year, length and label, the tracklist, and more from the same artist underneath.',
    alt: 'An album’s page: the cover and its details beside the tracklist',
  },
  {
    id: 'queue',
    label: 'Queue',
    text: 'Everything that plays next, in order. Drag songs to reorder them, move songs from the playlist into your queue, skip or remove anything.',
    alt: 'The queue: the song that’s playing, the songs added to the queue, then the rest of the list they’re playing from',
  },
  {
    id: 'history',
    label: 'Recently played',
    text: 'Every song you’ve played, grouped by day, with the time and where you played it from. Searchable, and kept on your PC.',
    alt: 'Recently played: the songs of each day, with the time each one was played',
  },
  {
    id: 'library',
    label: 'Library',
    text: 'Playlists, albums and artists in one grid, or in a sidebar you can filter, sort, pin to and fold into a slim rail.',
    alt: 'The library: a grid of playlists and albums, with tabs, a filter and sorting above it',
  },
  {
    id: 'local',
    label: 'Local files',
    text: 'Point it at your music folders. MP3, FLAC, ALAC, AAC, OGG and WAV play in the same queue as Spotify songs, with their tags and cover art.',
    alt: 'Local files: two music folders and the songs found in them',
  },
]

const open = ref(0)
</script>

<template>
  <section id="tour" class="wrap section">
    <h2 class="sr">Tour of the app</h2>
    <TabBar v-model="open" :tabs="pages" label="Pages of the app" controls="tour-page" />

    <div id="tour-page" role="tabpanel" :aria-labelledby="`tab-${pages[open]!.id}`">
      <div class="texts">
        <p v-for="(p, i) in pages" :key="p.id" class="lede" :class="{ on: open === i }">{{ p.text }}</p>
      </div>
      <ShotStack class="window">
        <AppShot v-for="(p, i) in pages" :key="p.id" :name="p.id" :alt="p.alt" :class="{ on: open === i }" />
      </ShotStack>
    </div>
  </section>
</template>

<style scoped>
/* Every text has the same place, as every picture has, so nothing moves when they change. */
.texts {
  display: grid;
}

.texts p {
  grid-area: 1 / 1;
  max-width: 68ch;
  opacity: 0;
  visibility: hidden;
}

.texts p.on {
  opacity: 1;
  visibility: visible;
  transition: opacity 0.4s var(--ease);
}

.window {
  --time: 0.5s;
  --curve: var(--ease);
  margin-top: 1.4rem;
}
</style>
