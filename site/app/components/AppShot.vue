<script setup lang="ts">
// A picture of the app's window from public/shots, at the size it's shown.
defineProps<{ name: string; alt: string; first?: boolean }>()
</script>

<template>
  <img
    :src="`/shots/${name}-1120.webp`"
    :srcset="`/shots/${name}-1120.webp 1120w, /shots/${name}-2160.webp 2160w`"
    sizes="(min-width: 1220px) 1120px, (min-width: 641px) 92vw, 640px"
    width="2160"
    height="1350"
    :alt="alt"
    :loading="first ? 'eager' : 'lazy'"
    :fetchpriority="first ? 'high' : undefined"
    decoding="async"
  />
</template>
