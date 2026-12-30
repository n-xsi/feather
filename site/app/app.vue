<script setup lang="ts">
import figtree from '@fontsource-variable/figtree/files/figtree-latin-wght-normal.woff2?url'

useHead({ link: [{ rel: 'preload', as: 'font', type: 'font/woff2', crossorigin: '', href: figtree }] })
</script>

<template>
  <NuxtLayout>
    <NuxtPage />
  </NuxtLayout>
</template>
