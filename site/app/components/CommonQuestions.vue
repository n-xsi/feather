<script setup lang="ts">
const questions = [
  {
    q: 'Is this made by Spotify?',
    a: 'No. Feather is an independent, open-source project. It uses Spotify’s public Web API and Spotify’s official Soloist player.',
  },
  {
    q: 'Do I need Spotify Premium?',
    a: 'Yes. Spotify only lets Premium accounts play through Soloist. Browsing works without it, playback doesn’t.',
  },
  {
    q: 'Why do I need my own developer app?',
    a: 'Spotify heavily limits the shared app IDs that open-source clients use. With an app of your own, the limits are yours alone. It’s free and takes about a minute.',
  },
  {
    q: 'Windows or macOS warned me. Is it safe?',
    a: 'Feather isn’t signed with a paid certificate, so both ask you to confirm. On Windows, click More info, then Run anyway. On a Mac, open System Settings, then Privacy & Security, and click Open Anyway. The source is public, every release is built from it on GitHub, and each download has a published SHA-256.',
  },
  {
    q: 'Which systems does it run on?',
    a: 'Windows 10 and 11 (64-bit), macOS 13 or newer on Macs with Apple silicon, and 64-bit Linux from about 2022 on (Ubuntu 22.04, Debian 12, Fedora 36 or newer), on X11 or Wayland. Intel Macs aren’t supported, because Spotify has no player for them.',
  },
  {
    q: 'Where is my data kept?',
    a: 'On Windows, settings and sign-in are in %APPDATA%\\Feather, caches and logs in %LOCALAPPDATA%\\Feather. On a Mac, they’re in ~/Library/Application Support/feather-player and ~/Library/Caches/feather-player. On Linux, they’re in ~/.config/feather-player and ~/.cache/feather-player. Nothing is sent anywhere except to Spotify and, for lyrics, the song’s details to LRCLIB and Unison.',
  },
]
</script>

<template>
  <section class="wrap section">
    <h2>Questions</h2>
    <dl class="terms questions">
      <div v-for="{ q, a } in questions" :key="q">
        <dt>{{ q }}</dt>
        <dd>{{ a }}</dd>
      </div>
    </dl>
  </section>
</template>

<style scoped>
/* The question on the left, its answer on the right. */
.questions {
  display: grid;
  gap: 1.5rem;
  margin-top: 1.75rem;
}

.questions > div {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 0.25rem var(--column-gap);
}

.questions dd {
  max-width: 68ch;
}

@media (max-width: 760px) {
  .questions > div {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
