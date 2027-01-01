<script setup lang="ts">
import figtree from '@fontsource-variable/figtree/files/figtree-latin-wght-normal.woff2?url'

// resona.nxsi.dev serves the same pages
const route = useRoute()
const url = computed(() => SITE_URL + route.path.replace(/\/?$/, '/'))
useHead({
  htmlAttrs: { 'data-song': useSong() },
  link: [{ rel: 'canonical', href: url }],
  meta: [{ property: 'og:url', content: url }],
})

// on the server only, or the browser loads the font twice
if (import.meta.server) {
  useHead({ link: [{ rel: 'preload', as: 'font', type: 'font/woff2', crossorigin: '', href: figtree }] })
}
</script>

<template>
  <NuxtLayout>
    <NuxtPage />
  </NuxtLayout>
</template>
