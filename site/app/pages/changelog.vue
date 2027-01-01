<script setup lang="ts">
import type { Entry } from '~~/server/api/changelog.get'

const { data: entries } = await useFetch<Entry[]>('/api/changelog', { key: 'changelog' })
useSeoMeta({ title: 'Changelog, Feather', description: 'What changed in each version of Feather.' })
</script>

<template>
  <div class="light page">
    <div class="wrap">
      <h1>Changelog</h1>
      <p>
        Every version can still be downloaded from <a :href="`${REPO_URL}/releases`">GitHub</a>.
      </p>
      <article v-for="e in entries" :id="`v${e.version}`" :key="e.version" class="entry">
        <h2>
          <a :href="`#v${e.version}`">{{ e.version }}</a>
        </h2>
        <div v-html="e.html" />
      </article>
    </div>
  </div>
</template>

<style scoped>
h2 a {
  text-decoration: none;
}

h2 a:hover {
  text-decoration: underline;
}

article :deep(li + li) {
  margin-top: 0.4rem;
}
</style>
