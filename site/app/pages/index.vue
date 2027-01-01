<script setup lang="ts">
const song = useSong()
</script>

<template>
  <div>
    <section class="light first">
      <HomeShot />
    </section>

    <section class="wrap about">
      <p class="lead">
        The official Spotify app is a website that runs in its own copy of Chromium. Feather is a regular program,
        written in Rust. It’s a 10 MB download and uses about 160 MB of memory while playing. For the same song on the
        same PC, Spotify 1.3.13 used 759 MB.
      </p>
      <div>
        <p>
          You need Spotify Premium. The sound comes from Soloist, Spotify’s own player without a window, and that only
          works with Premium accounts.
        </p>
        <p>
          You also have to register an app on Spotify’s developer site. It’s free and takes a minute, and Feather shows
          you what to click. It’s on the <NuxtLink to="/setup">setup page</NuxtLink> too.
        </p>
      </div>
    </section>

    <FullScreen />

    <section class="wrap pair">
      <figure class="artist">
        <SongShot
          class="window"
          :song="song"
          name="artist"
          alt="The page of the band Gorillaz in Feather, with a wide banner, a Play button and their popular songs"
          :width="1532"
          :height="1021"
          :phone="[860, 1120]"
        />
        <figcaption>
          <h3>Every song by an artist</h3>
          <p class="text">The All songs tab lists everything they’re on, features included, and you can filter it.</p>
        </figcaption>
      </figure>
      <figure class="history">
        <SongShot
          class="window"
          :song="song"
          name="history"
          alt="Recently played in a narrow window: songs by day, each with the time it was played"
          :width="744"
          :height="1026"
        />
        <figcaption>
          <h3>What you played, and when</h3>
          <p class="text">It’s only saved on your computer. In private mode it isn’t saved at all.</p>
        </figcaption>
      </figure>
    </section>

    <section class="wrap themes">
      <ThemeSlices />
      <h2>Or pick a theme</h2>
      <p class="text">
        If you don’t want the colours to change with every cover, there are four themes: Graphite, Ember, Forest and
        Midnight. You can make your own too. The picture shows them in the frosted glass style.
      </p>
    </section>

    <section class="wrap rest">
      <div>
        <h2>What else it does</h2>
        <p class="text">
          It plays lossless, up to 24-bit/44.1 kHz. Your own MP3, FLAC, M4A, OGG and WAV files go in the same queue as
          everything else, and similar songs play when your music ends.
        </p>
        <p class="text">
          If something’s playing on your phone or a speaker, you’ll see it in Feather and can move it to the PC. Playlists
          can be reordered by dragging. Media keys work on Mac and Linux, and so do the controls on AirPods.
        </p>
        <p class="text">
          It can also show Spotify’s home page and its own playlists, like Daily Mix and New Music Friday. That takes a
          second sign-in, which Spotify doesn’t support for other apps, so it’s off until you turn it on.
        </p>
      </div>
      <div>
        <h2>What’s missing</h2>
        <p class="text">
          There are no podcasts, audiobooks or videos. You can’t download songs to play offline, and there’s no crossfade
          or equalizer. Media keys don’t work on Windows.
        </p>
        <p class="text">Intel Macs aren’t supported, because Spotify has no player for them.</p>
      </div>
    </section>

    <DownloadList />
  </div>
</template>

<style scoped>
/* fills the first view, with the window in the middle */
.first {
  display: grid;
  align-content: center;
  min-height: min(100svh, 100vw);
  padding: var(--header) 0 5rem;
}

.first::before {
  background:
    radial-gradient(1400px 740px at calc(50% - 240px) 44%, var(--spot-1)),
    radial-gradient(1240px 640px at calc(50% + 440px) 52%, var(--spot-2)),
    radial-gradient(1000px 340px at calc(50% + 60px) 76%, var(--spot-3)),
    color-mix(in oklab, var(--cover-1) 9%, var(--page));
}

.about {
  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 4fr);
  gap: 2rem 5rem;
  align-items: start;
  margin-block: 3.5rem 6rem;
}

.lead {
  font-size: 1.75rem;
  font-weight: 480;
  line-height: 1.38;
  letter-spacing: -0.018em;
  text-wrap: balance;
}

.about div {
  display: grid;
  gap: 0.9rem;
  padding-top: 0.35rem;
  color: var(--dim);
}

.pair {
  display: grid;
  grid-template-columns: 2fr 1fr;
  gap: 1.5rem;
  align-items: start;
  margin-top: 6.5rem;
}

.history {
  margin-top: 7rem;
}

figcaption {
  margin-top: 1.4rem;
}

figcaption .text {
  margin-top: 0.3rem;
}

.themes {
  margin-top: 6rem;
}

.themes h2 {
  margin-top: 2.25rem;
}

.rest {
  display: grid;
  grid-template-columns: minmax(0, 7fr) minmax(0, 4fr);
  gap: 3rem 5rem;
  margin-top: 6rem;
}

.rest .text + .text {
  margin-top: 0.9rem;
}

@media (max-width: 860px) {
  .about,
  .rest {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 640px) {
  .first {
    padding-bottom: 3rem;
  }
  .about {
    margin-block: 2rem 4.5rem;
  }
  .lead {
    font-size: 1.375rem;
  }
  .pair {
    grid-template-columns: minmax(0, 1fr);
    gap: 3.5rem;
    margin-top: 5rem;
  }
  .history {
    margin: 0 0 0 18%;
  }
  .themes,
  .rest {
    margin-top: 5rem;
  }
}
</style>
