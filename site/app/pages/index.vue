<script setup lang="ts">
const { data: rel } = await useRelease()

const more = [
  {
    title: 'Lossless audio',
    text: 'Songs play through Spotify Soloist, Spotify’s own player, which streams lossless (up to 24-bit/44.1 kHz) for Premium accounts. The Spotify app doesn’t need to be running.',
  },
  {
    title: 'Music on your other devices',
    text: 'While your phone or a speaker has the music, Resona shows which one it is. One click brings the song to this PC, where it left off.',
  },
  {
    title: 'Radio after a single song',
    text: 'Play one song on its own and Resona keeps going with similar ones, from the same artist, their genres and your favourites.',
  },
  {
    title: 'Playlists you can edit',
    text: 'Drag songs to reorder them, remove them, or right-click any song to add it to a playlist.',
  },
  {
    title: 'Daily Mix and Discover Weekly',
    text: 'Resona can show the shelves of Spotify’s own home page, with the playlists it makes for you. It asks first, because Spotify doesn’t support that for other apps.',
  },
  {
    title: 'Updates when you say so',
    text: 'Resona tells you when a new version is out. One click downloads it, checks it against its published SHA-256 and installs it. Or let updates install on their own.',
  },
]

const downloads = computed(() => [
  { name: 'Windows installer', size: megabytes(rel.value?.setupSize ?? 0), url: rel.value?.setupUrl },
  { name: 'Windows zip, no installer', size: megabytes(rel.value?.zipSize ?? 0), url: rel.value?.zipUrl },
  { name: 'Linux zip', size: megabytes(rel.value?.linuxSize ?? 0), url: rel.value?.linuxUrl },
])

// The app's defaults, grouped as in its settings (src/ui/keybinds.rs).
const shortcuts: { group: string; keys: [combos: string[][], action: string][] }[] = [
  {
    group: 'Playback',
    keys: [
      [[['Space']], 'Play or pause'],
      [[['Ctrl', '→'], ['Ctrl', '←']], 'Next or previous song'],
      [[['Shift', '→'], ['Shift', '←']], 'Forward or back 10 seconds'],
      [[['Ctrl', 'S']], 'Shuffle'],
      [[['Ctrl', 'R']], 'Repeat'],
      [[['Ctrl', 'L']], 'Like the song'],
    ],
  },
  {
    group: 'Volume',
    keys: [
      [[['Ctrl', '↑'], ['Ctrl', '↓']], 'Louder or quieter'],
      [[['M']], 'Mute'],
    ],
  },
  {
    group: 'Navigation',
    keys: [
      [[['Ctrl', 'K']], 'Search'],
      [[['Alt', '←'], ['Alt', '→']], 'Back or forward'],
      [[['Ctrl', 'F']], 'Full-screen player'],
      [[['F11']], 'Full screen'],
      [[['Ctrl', 'Y']], 'Lyrics'],
      [[['Ctrl', 'J']], 'Show or hide Up next'],
      [[['Ctrl', 'Shift', 'J']], 'Queue'],
      [[['Ctrl', 'H']], 'Recently played'],
      [[['Ctrl', 'B']], 'Fold the sidebar'],
      [[['Ctrl', ',']], 'Settings'],
    ],
  },
]

const questions = [
  {
    q: 'Is this made by Spotify?',
    a: 'No. Resona is an independent, open-source project. It uses Spotify’s public Web API and Spotify’s official Soloist player.',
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
    q: 'Windows warned me. Is it safe?',
    a: 'The installer isn’t code-signed (certificates cost money), so SmartScreen may ask you to confirm: click More info, then Run anyway. The source is public, every release is built from it on GitHub, and each download has a published SHA-256.',
  },
  {
    q: 'Which systems does it run on?',
    a: 'Windows 10 and 11 (64-bit), and 64-bit Linux from about 2022 on (Ubuntu 22.04, Debian 12, Fedora 36 or newer), on X11 or Wayland. A Mac version isn’t planned yet.',
  },
  {
    q: 'Where is my data kept?',
    a: 'On Windows, settings and sign-in are in %APPDATA%\\Resona, caches and logs in %LOCALAPPDATA%\\Resona. On Linux, they’re in ~/.config/Resona and ~/.cache/Resona. Nothing is sent anywhere except to Spotify and, for lyrics, the song’s details to LRCLIB and Unison.',
  },
]
</script>

<template>
  <div>
    <HomeShot />

    <section id="usage" class="wrap section usage">
      <div class="usage-text">
        <h2>Lighter than the Spotify app</h2>
        <p class="lede">
          The official app is a web browser underneath. Resona is a single program that draws itself on the graphics
          card, and while it’s minimized only the player keeps running.
        </p>
        <p class="method">
          Measured on one PC (Ryzen 7 7700X, 32 GB, Windows 11) with Resona 0.4.2 and Spotify 1.3.13, each playing the
          same song, then paused and minimized, for a minute each. Memory is Task Manager’s figure, summed over each
          app’s processes, with Resona’s player included. Both used under 0.3% of the CPU. Your numbers will vary.
        </p>
      </div>
      <UsageChart />
    </section>

    <AppTour />

    <LyricsFilm />

    <section class="wrap section">
      <h2>What else it does</h2>
      <dl class="more">
        <div v-for="m in more" :key="m.title">
          <dt>{{ m.title }}</dt>
          <dd>{{ m.text }}</dd>
        </div>
      </dl>
    </section>

    <section id="setup" class="wrap section">
      <h2>Set up once, in about five minutes</h2>
      <p class="lede">
        Resona signs in with a free Spotify developer app of your own and plays through Spotify’s own player, which
        needs Spotify Premium.
      </p>
      <div class="setup">
        <div class="get">
          <h3>Resona {{ rel?.version }}</h3>
          <p v-if="rel?.date">Released {{ shortDate(rel.date) }}</p>
          <ul>
            <li v-for="d in downloads" :key="d.name">
              <a :href="d.url"
                >{{ d.name }} <span class="num">{{ d.size }}</span></a
              >
            </li>
            <li>
              <NuxtLink to="/arch">Arch Linux <span>with pacman</span></NuxtLink>
            </li>
          </ul>
        </div>
        <ol>
          <li>
            <h3>Install</h3>
            <p>
              On Windows, run the installer. It doesn’t need admin rights. If SmartScreen asks, choose
              <strong>More info</strong>, then <strong>Run anyway</strong>. On Linux, unzip the download and run
              <code>./resona</code>.
            </p>
          </li>
          <li>
            <h3>Create a developer app</h3>
            <p>
              In the <a href="https://developer.spotify.com/dashboard">Spotify developer dashboard</a>, click
              <strong>Create app</strong>, tick <strong>Web API</strong> and add this redirect URI. Then paste the app’s
              <strong>Client ID</strong> into Resona.
            </p>
            <CopyCode class="uri" text="http://127.0.0.1:8898/login" what="the redirect URI" />
          </li>
          <li>
            <h3>Set up the player</h3>
            <p>
              In Resona’s settings, under <strong>Playback</strong>, click <strong>Get a key</strong>, create one and
              paste it in. Then pick <strong>Resona</strong> once from the devices list in Spotify on your phone.
            </p>
          </li>
        </ol>
      </div>
    </section>

    <section id="shortcuts" class="wrap section">
      <h2>Keyboard shortcuts</h2>
      <p class="lede">These are the defaults. You can change every one of them in Settings.</p>
      <div class="keys">
        <div v-for="s in shortcuts" :key="s.group" :class="s.group.toLowerCase()">
          <h3>{{ s.group }}</h3>
          <ul>
            <li v-for="[combos, action] in s.keys" :key="action">
              <span class="combos">
                <span v-for="(combo, i) in combos" :key="i">
                  <kbd v-for="k in combo" :key="k">{{ k }}</kbd>
                </span>
              </span>
              {{ action }}
            </li>
          </ul>
        </div>
      </div>
    </section>

    <section class="wrap section">
      <h2>Questions</h2>
      <dl class="questions">
        <div v-for="{ q, a } in questions" :key="q">
          <dt>{{ q }}</dt>
          <dd>{{ a }}</dd>
        </div>
      </dl>
    </section>
  </div>
</template>

<style scoped>
.usage {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 2.5rem clamp(3rem, 7vw, 7rem);
}

.usage-text {
  display: flex;
  flex-direction: column;
}

.method {
  max-width: 62ch;
  margin-top: auto;
  padding-top: 2rem;
  color: var(--faint);
  font-size: 0.875rem;
  line-height: 1.55;
}

dt {
  font-size: 1.125rem;
  font-weight: 650;
  line-height: 1.35;
  letter-spacing: -0.008em;
}

dd {
  color: var(--dim);
}

.more {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 2.5rem clamp(3rem, 7vw, 7rem);
  margin-top: 2.75rem;
}

.more dd {
  max-width: 58ch;
  margin-top: 0.4rem;
}

/* The downloads beside the steps. */
.setup {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  align-items: start;
  gap: 2.5rem clamp(3rem, 7vw, 7rem);
  margin-top: 2.75rem;
}

.get {
  padding: 1.75rem;
  border-radius: var(--r-panel);
  background: var(--hover);
}

.get > p {
  color: var(--dim);
}

.get ul {
  margin: 1.1rem -0.75rem -0.6rem;
}

.get a {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.65rem 0.75rem;
  border-radius: var(--r-ctrl);
  font-weight: 600;
  text-decoration: none;
  transition: background-color 0.2s var(--ease);
}

.get a:hover {
  background: var(--lifted);
}

.get a span {
  color: var(--dim);
  font-weight: 400;
}

.setup ol {
  display: grid;
  gap: 2.25rem;
  counter-reset: step;
}

.setup ol li {
  position: relative;
  padding-left: 2.5rem;
  counter-increment: step;
}

.setup ol li::before {
  content: counter(step);
  position: absolute;
  left: 0;
  color: var(--faint);
  font-size: 1.125rem;
  font-weight: 650;
  line-height: 1.35;
}

.setup ol p {
  max-width: 62ch;
  margin-top: 0.4rem;
  color: var(--dim);
}

.uri {
  width: fit-content;
  max-width: 100%;
  margin-top: 1rem;
}

/* Playback and Volume on the left, Navigation on the right. */
.keys {
  display: grid;
  grid-template: 'playback navigation' auto 'volume navigation' 1fr / minmax(0, 1fr) minmax(0, 1fr);
  gap: 2.5rem clamp(3rem, 7vw, 7rem);
  margin-top: 2.75rem;
}

.playback {
  grid-area: playback;
}

.volume {
  grid-area: volume;
}

.navigation {
  grid-area: navigation;
}

.keys ul {
  display: grid;
  gap: 0.7rem;
  margin-top: 1rem;
}

.keys li {
  display: grid;
  grid-template-columns: 12.5rem minmax(0, 1fr);
  align-items: center;
  color: var(--dim);
}

.combos {
  display: flex;
  gap: 0.9rem;
}

.combos > span {
  display: flex;
  gap: 0.25rem;
}

kbd {
  display: grid;
  place-items: center;
  min-width: 1.8rem;
  height: 1.8rem;
  padding: 0 0.5rem;
  border-radius: var(--r-key);
  background: var(--raised);
  color: var(--text);
  font: 600 0.8125rem var(--font);
}

/* The question on the left, its answer on the right. */
.questions {
  display: grid;
  gap: 2.25rem;
  margin-top: 2.75rem;
}

.questions > div {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 0.4rem clamp(3rem, 7vw, 7rem);
}

.questions dd {
  max-width: 68ch;
}

@media (max-width: 980px) {
  .usage,
  .setup {
    grid-template-columns: minmax(0, 1fr);
  }
  .method {
    order: 1;
  }
}

@media (max-width: 760px) {
  .more,
  .questions > div {
    grid-template-columns: minmax(0, 1fr);
  }
  .more {
    gap: 2rem;
  }
  .keys {
    grid-template: 'playback' 'volume' 'navigation' / minmax(0, 1fr);
  }
  .keys li {
    grid-template-columns: 11.5rem minmax(0, 1fr);
  }
}

@media (max-width: 400px) {
  .get {
    padding: 1.35rem;
  }
}
</style>
