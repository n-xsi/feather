<script setup lang="ts">
const { data: rel } = await useRelease()
const download = useDownload(rel)
const route = useRoute()
const front = computed(() => route.path === '/')
</script>

<template>
  <header class="top">
    <div class="wrap row">
      <component :is="front ? 'h1' : 'p'" class="brand">
        <NuxtLink to="/"><AppLogo /><span class="sr">Feather</span></NuxtLink>
      </component>
      <nav aria-label="Site">
        <NuxtLink to="/#tour" aria-current-value="false">Tour</NuxtLink>
        <NuxtLink to="/#setup" aria-current-value="false">Setup</NuxtLink>
        <NuxtLink to="/#shortcuts" aria-current-value="false" class="wide-only">Shortcuts</NuxtLink>
        <NuxtLink to="/changelog">Changelog</NuxtLink>
      </nav>
      <div class="actions">
        <a class="btn btn-main" :href="download.url"><AppIcon name="download" />{{ download.label }}</a>
        <a class="btn" :href="REPO_URL">Source code</a>
      </div>
    </div>
  </header>
</template>

<style scoped>
/* The name and the two buttons on one row. It stays at the top, 8px of its height scrolling away
   first; its lower edge fades, so what passes under it isn't cut off. */
.top {
  position: sticky;
  top: -8px;
  z-index: 10;
  padding: 20px 0;
  background: linear-gradient(var(--page) calc(100% - 12px), transparent);
}

.row {
  display: grid;
  grid-template: 'brand nav actions' 2.5rem / 1fr auto auto;
  align-items: center;
  gap: 0 1.9rem;
}

.brand {
  --bars: 6px;
  grid-area: brand;
  margin: 0;
}

.brand a {
  display: block;
  width: fit-content;
}

nav {
  grid-area: nav;
  display: flex;
  gap: 1.5rem;
  font-size: 0.94rem;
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
  gap: 0.5rem;
}

/* Too narrow for one row: the links go below. */
@media (max-width: 860px) {
  .top {
    position: static;
  }
  .row {
    grid-template: 'brand actions' 2.5rem 'nav nav' auto / 1fr auto;
    row-gap: 0.7rem;
  }
}

/* A phone: the links beside the name, both buttons across the screen. */
@media (max-width: 640px) {
  .top {
    padding: 14px 0 18px;
  }
  .row {
    grid-template: 'brand nav' 2.5rem 'actions actions' auto / 1fr auto;
    gap: 0.6rem 1rem;
  }
  .brand {
    --bars: 5px;
  }
  nav {
    gap: 1rem;
  }
  .wide-only {
    display: none;
  }
  .actions {
    flex-wrap: wrap;
  }
  .actions .btn {
    flex: 1 1 auto;
    height: 2.75rem;
    padding: 0 0.5rem;
  }
}

/* The narrowest phones: the same, a little smaller. */
@media (max-width: 350px) {
  .brand {
    --bars: 4px;
  }
  nav {
    gap: 0.7rem;
    font-size: 0.85rem;
  }
}
</style>
