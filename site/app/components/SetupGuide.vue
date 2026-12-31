<script setup lang="ts">
const { data: rel } = await useRelease()

const downloads = computed(() => [
  { name: 'Windows installer', size: megabytes(rel.value?.setupSize ?? 0), url: rel.value?.setupUrl },
  { name: 'Windows zip, no installer', size: megabytes(rel.value?.zipSize ?? 0), url: rel.value?.zipUrl },
  { name: 'Mac, Apple silicon', size: megabytes(rel.value?.macSize ?? 0), url: rel.value?.macUrl },
  { name: 'Linux zip', size: megabytes(rel.value?.linuxSize ?? 0), url: rel.value?.linuxUrl },
])
</script>

<template>
  <section id="setup" class="wrap section">
    <h2>Set up once, in about five minutes</h2>
    <p class="lede">
      Feather signs in with a free Spotify developer app of your own and plays through Spotify’s own player, which
      needs Spotify Premium.
    </p>
    <div class="setup">
      <div class="get">
        <h3>Feather {{ rel?.version }}</h3>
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
      <ol class="steps">
        <li>
          <h3>Install</h3>
          <p>
            On Windows, run the installer. It doesn’t need admin rights. If SmartScreen asks, choose
            <strong>More info</strong>, then <strong>Run anyway</strong>.
          </p>
          <p>
            On a Mac, open the download and drag Feather to the Applications folder. macOS stops it the first time: in
            System Settings, under <strong>Privacy &amp; Security</strong>, click <strong>Open Anyway</strong>.
          </p>
          <p>
            On Linux, unzip the download and run <code>./feather-player</code>.
          </p>
        </li>
        <li>
          <h3>Create a developer app</h3>
          <p>
            In the <a href="https://developer.spotify.com/dashboard">Spotify developer dashboard</a>, click
            <strong>Create app</strong>, tick <strong>Web API</strong> and add this redirect URI. Then paste the app’s
            <strong>Client ID</strong> into Feather.
          </p>
          <CopyCode class="uri" text="http://127.0.0.1:8898/login" what="the redirect URI" />
        </li>
        <li>
          <h3>Set up the player</h3>
          <p>
            In Feather’s settings, under <strong>Playback</strong>, click <strong>Get a key</strong>, create one and
            paste it in. Then pick <strong>Feather</strong> once from the devices list in Spotify on your phone.
          </p>
        </li>
      </ol>
    </div>
  </section>
</template>

<style scoped>
/* The downloads beside the steps. */
.setup {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  align-items: start;
  gap: 2rem var(--column-gap);
  margin-top: 1.75rem;
}

.get {
  padding: 1.4rem;
  border-radius: var(--r-panel);
  background: var(--hover);
}

.get > p {
  color: var(--dim);
}

.get ul {
  margin: 0.8rem -0.7rem -0.6rem;
}

.get a {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.5rem 0.7rem;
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

.steps {
  gap: 1.6rem;
}

.steps li::before {
  font-size: 1.0625rem;
  line-height: 1.35;
}

.steps p {
  max-width: 62ch;
  margin-top: 0.25rem;
  color: var(--dim);
}

.uri {
  width: fit-content;
  max-width: 100%;
  margin-top: 0.75rem;
}

@media (max-width: 860px) {
  .setup {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
