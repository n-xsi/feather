<script setup lang="ts">
import type { Entry } from '~~/server/api/changelog.get'

const { data: entries } = await useFetch<Entry[]>('/api/changelog', { key: 'changelog' })
useHead({ title: 'Changelog, Resona' })
</script>

<template>
  <div class="wrap page">
    <h1>Changelog</h1>
    <p class="lede">
      What changed in each version. Resona tells you when a new one is out. Downloads for every version are on
      <a href="https://github.com/n-xsi/resona/releases">GitHub</a>.
    </p>
    <article v-for="e in entries" :id="`v${e.version}`" :key="e.version">
      <h2>
        <a :href="`#v${e.version}`">{{ e.version }}</a>
      </h2>
      <div class="notes" v-html="e.html" />
    </article>
  </div>
</template>

<style scoped>
/* The version stays beside its notes while they scroll by. */
article {
  display: grid;
  grid-template-columns: 9rem minmax(0, 1fr);
  margin-top: 4rem;
  scroll-margin-top: 1rem;
}

h2 {
  position: sticky;
  top: 6.5rem;
  align-self: start;
  font-size: 1.5rem;
  line-height: 1.2;
}

h2 a {
  text-decoration: none;
}

h2 a:hover {
  text-decoration: underline;
}

.notes {
  max-width: 68ch;
  color: var(--dim);
}

.notes :deep(li + li) {
  margin-top: 0.8rem;
}

@media (max-width: 760px) {
  article {
    grid-template-columns: minmax(0, 1fr);
    gap: 0.75rem;
    margin-top: 3rem;
  }
  h2 {
    position: static;
  }
}
</style>
