<script setup lang="ts">
const { data: rel } = await useRelease()
const download = useDownload(rel)
const route = useRoute()
</script>

<template>
  <header class="top">
    <div class="wrap row">
      <component :is="route.path === '/' ? 'h1' : 'p'" class="brand">
        <NuxtLink to="/"><AppLogo /><span class="sr">Feather</span></NuxtLink>
      </component>
      <nav aria-label="Site">
        <NuxtLink to="/setup">Setup</NuxtLink>
        <NuxtLink to="/changelog">Changelog</NuxtLink>
      </nav>
      <div class="actions">
        <a class="btn btn-main direct" :href="download.url"><AppIcon name="download" />{{ download.label }}</a>
        <NuxtLink class="btn btn-main list" to="/#download">Download</NuxtLink>
        <a class="btn" :href="REPO_URL">Source code</a>
      </div>
    </div>
  </header>
</template>

<style scoped>
.top {
  position: absolute;
  inset: 0 0 auto;
  z-index: 1;
}

.row {
  display: flex;
  align-items: center;
  gap: 1.9rem;
  height: var(--header);
}

.brand {
  --bars: 6px;
  margin-right: auto;
}

.brand a {
  display: block;
}

nav {
  display: flex;
  gap: 1.5rem;
}

nav a {
  padding: 0.5rem 0;
  color: var(--dim);
  font-size: 0.9375rem;
  font-weight: 500;
  text-decoration: none;
}

nav a:hover,
nav a[aria-current='page'] {
  color: var(--text);
  text-decoration: underline;
  text-decoration-color: currentColor;
}

.actions {
  display: flex;
  gap: 0.5rem;
}

.list {
  display: none;
}

@media (max-width: 800px) {
  .row {
    gap: 1rem;
  }
  .btn {
    padding-inline: 0.85rem;
  }
}

@media (max-width: 720px) {
  .row {
    flex-wrap: wrap;
    align-content: center;
    gap: 0.8rem 1rem;
  }
  nav {
    gap: 1.1rem;
  }
  .brand {
    --bars: 5px;
  }
  .actions {
    width: 100%;
  }
  .actions .btn {
    flex: 1;
  }
}

/* phones and tablets can't run it */
@media (max-width: 720px), (hover: none) and (pointer: coarse) {
  .direct {
    display: none;
  }
  .list {
    display: inline-flex;
  }
}
</style>
