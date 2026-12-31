<script setup lang="ts">
const more = [
  {
    title: 'Lossless audio',
    text: 'Songs play through Spotify Soloist, Spotify’s own player, which streams lossless (up to 24-bit/44.1 kHz) for Premium accounts. The Spotify app doesn’t need to be running.',
  },
  {
    title: 'Music on your other devices',
    text: 'While your phone or a speaker has the music, Feather shows which one it is. One click brings the song to this PC, where it left off.',
  },
  {
    title: 'Radio after a single song',
    text: 'Play one song on its own and Feather keeps going with similar ones, from the same artist, their genres and your favourites.',
  },
  {
    title: 'Playlists you can edit',
    text: 'Drag songs to reorder them, remove them, or right-click any song to add it to a playlist.',
  },
  {
    title: 'Themes, solid or glass',
    text: 'The colours can follow the cover, stay with one of four themes, or be your own. Panels can be solid or frosted glass.',
  },
  {
    title: 'The queue in full screen',
    text: 'The full-screen player shows the lyrics or what’s next beside the cover. Its buttons leave while the mouse is at rest.',
  },
  {
    title: 'Daily Mix and Discover Weekly',
    text: 'Feather can show the shelves of Spotify’s own home page, with the playlists it makes for you. It asks first, because Spotify doesn’t support that for other apps.',
  },
  {
    title: 'Updates when you say so',
    text: 'Feather tells you when a new version is out. One click downloads it, checks it against its published SHA-256 and installs it. Or let updates install on their own.',
  },
]
</script>

<template>
  <section class="wrap section">
    <h2>What else it does</h2>
    <dl class="terms more">
      <div v-for="m in more" :key="m.title">
        <dt>{{ m.title }}</dt>
        <dd>{{ m.text }}</dd>
      </div>
    </dl>
  </section>
</template>

<style scoped>
.more {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 1.75rem var(--column-gap);
  margin-top: 1.75rem;
}

.more dd {
  max-width: 58ch;
  margin-top: 0.25rem;
}

@media (max-width: 760px) {
  .more {
    grid-template-columns: minmax(0, 1fr);
    gap: 1.5rem;
  }
}
</style>
