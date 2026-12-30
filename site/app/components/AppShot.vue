<script setup lang="ts">
// A picture of the app's window from public/shots, at the size it's shown.
defineProps<{ name: string; alt: string; first?: boolean }>()
</script>

<template>
  <img
    :src="`/shots/${name}-1320.webp`"
    :srcset="`/shots/${name}-1320.webp 1320w, /shots/${name}-2160.webp 2160w`"
    sizes="(min-width: 2000px) 66vw, (min-width: 1435px) 1320px, (min-width: 641px) 92vw, 760px"
    width="2160"
    height="1350"
    :alt="alt"
    :loading="first ? 'eager' : 'lazy'"
    :fetchpriority="first ? 'high' : undefined"
    decoding="async"
  />
</template>
