<script setup lang="ts">
import figtree from '@fontsource-variable/figtree/files/figtree-latin-wght-normal.woff2?url'

// In the page's own HTML only: added again by the browser, it would ask for the font twice.
if (import.meta.server) {
  useHead({ link: [{ rel: 'preload', as: 'font', type: 'font/woff2', crossorigin: '', href: figtree }] })
}
</script>

<template>
  <NuxtLayout>
    <NuxtPage />
  </NuxtLayout>
</template>
