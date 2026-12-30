<script setup lang="ts">
const { data: rel } = await useRelease()
const download = useDownload(rel)
const route = useRoute()
const front = computed(() => route.path === '/')
</script>

<template>
  <div class="site">
    <a class="btn skip" href="#main">Skip to the page</a>

    <header class="top">
      <div class="wrap row">
        <component :is="front ? 'h1' : 'p'" class="brand">
          <NuxtLink to="/"><ResonaMark />Resona</NuxtLink>
        </component>
        <nav aria-label="Site">
          <NuxtLink to="/#tour" aria-current-value="false">Tour</NuxtLink>
          <NuxtLink to="/#setup" aria-current-value="false">Setup</NuxtLink>
          <NuxtLink to="/#shortcuts" aria-current-value="false" class="wide-only">Shortcuts</NuxtLink>
          <NuxtLink to="/changelog">Changelog</NuxtLink>
        </nav>
        <div class="actions">
          <a class="btn btn-main" :href="download.url"><AppIcon name="download" />{{ download.label }}</a>
          <a class="btn" href="https://github.com/n-xsi/resona">Source code</a>
        </div>
      </div>
    </header>

    <main id="main" tabindex="-1">
      <slot />
    </main>

    <footer class="foot">
      <div class="wrap foot-row">
        <div class="small">
          <p>
            Resona is free and open source under the MIT license. It’s an independent project, not affiliated with or
            endorsed by Spotify.
          </p>
          <p>
            The covers in the pictures are public domain works from the Cleveland Museum of Art. The songs and artists
            are made up.
          </p>
        </div>
        <ul>
          <li><a href="https://github.com/n-xsi/resona">Source code</a></li>
          <li><a href="https://github.com/n-xsi/resona/releases">All releases</a></li>
          <li><NuxtLink to="/changelog">Changelog</NuxtLink></li>
          <li><a href="https://github.com/n-xsi/resona/issues">Report a problem</a></li>
        </ul>
      </div>
    </footer>
  </div>
</template>

<style scoped>
/* On a short page the footer still ends the window. */
.site {
  display: flex;
  flex-direction: column;
  min-height: 100svh;
}

main {
  flex: 1 0 auto;
}

.skip {
  position: fixed;
  top: 12px;
  left: 12px;
  z-index: 20;
  translate: 0 -200%;
}

.skip:focus {
  translate: none;
}

/* The name and the two buttons on one row. It stays at the top, 16px of its height scrolling away
   first; its lower edge fades, so what passes under it isn't cut off. */
.top {
  position: sticky;
  top: -16px;
  z-index: 10;
  padding: 28px 0;
  background: linear-gradient(var(--page) calc(100% - 16px), transparent);
}

.row {
  display: grid;
  grid-template: 'brand nav actions' 3rem / 1fr auto auto;
  align-items: center;
  gap: 0 2.25rem;
}

.brand {
  grid-area: brand;
  margin: 0;
  font-size: 2.625rem;
  font-weight: 700;
  line-height: 1;
  letter-spacing: -0.035em;
  transform-origin: 0 50%;
}

.brand a {
  display: flex;
  align-items: center;
  width: fit-content;
  gap: 0.9rem;
  text-decoration: none;
}

.brand svg {
  width: 3rem;
  height: 3rem;
}

/* The name settles to a header's size as the page starts to scroll. */
@supports (animation-timeline: scroll()) {
  .brand {
    animation: settle linear both;
    animation-timeline: scroll(root);
    animation-range: 0 140px;
  }
}

@keyframes settle {
  to {
    scale: 0.7;
  }
}

nav {
  grid-area: nav;
  display: flex;
  gap: 1.6rem;
}

nav a {
  padding: 0.5rem 0;
  color: var(--dim);
  font-weight: 500;
  text-decoration: none;
  transition: color 0.2s var(--ease);
}

nav a:hover,
nav a[aria-current='page'] {
  color: var(--text);
}

.actions {
  grid-area: actions;
  display: flex;
  gap: 0.6rem;
}

.foot {
  margin-top: clamp(6rem, 4rem + 6vw, 10rem);
  padding: 3.5rem 0 4rem;
  background: var(--frame);
}

.foot-row {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 2.5rem 5rem;
}

.small {
  display: grid;
  gap: 0.9rem;
  max-width: 62ch;
  color: var(--faint);
  font-size: 0.94rem;
}

.foot ul {
  display: grid;
  grid-template-columns: auto auto;
  align-content: start;
  gap: 0.7rem 3.5rem;
}

.foot ul a {
  color: var(--dim);
  text-decoration: none;
}

.foot ul a:hover {
  color: var(--text);
}

@media (max-width: 1100px) {
  .row {
    column-gap: 1.75rem;
  }
  .brand {
    font-size: 2.1rem;
  }
  .brand svg {
    width: 2.4rem;
    height: 2.4rem;
  }
  nav {
    gap: 1.2rem;
  }
}

/* Too narrow for one row: the links go below. */
@media (max-width: 980px) {
  .top {
    position: static;
    padding-bottom: 24px;
  }
  .row {
    grid-template: 'brand actions' 3rem 'nav nav' auto / 1fr auto;
    row-gap: 0.9rem;
  }
  .brand {
    animation: none;
  }
}

/* A phone: the links beside the name, both buttons across the screen. */
@media (max-width: 640px) {
  .top {
    padding: 16px 0 20px;
  }
  .row {
    grid-template: 'brand nav' 3rem 'actions actions' auto / 1fr auto;
    gap: 0.75rem 1rem;
  }
  .brand {
    font-size: 1.75rem;
  }
  .brand a {
    gap: 0.6rem;
  }
  .brand svg {
    width: 2rem;
    height: 2rem;
  }
  nav {
    gap: 1rem;
    font-size: 0.94rem;
  }
  .wide-only {
    display: none;
  }
  .actions {
    gap: 0.5rem;
  }
  .actions .btn {
    flex: 1 1 auto;
    padding: 0 0.75rem;
    font-size: 0.94rem;
  }
  .foot ul {
    column-gap: 2.5rem;
  }
}
</style>
