<script setup lang="ts">
import figtree from '@fontsource-variable/figtree/files/figtree-latin-wght-normal.woff2?url'

// The old address shows the same pages; this is the one for search engines to list.
const route = useRoute()
useHead({ link: [{ rel: 'canonical', href: () => SITE_URL + route.path.replace(/\/?$/, '/') }] })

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
