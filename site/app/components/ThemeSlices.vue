<script setup lang="ts">
const themes = ['Graphite', 'Ember', 'Forest', 'Midnight']
</script>

<template>
  <div class="slices window">
    <img
      v-for="t in themes"
      :key="t"
      :src="`/shots/theme-${t.toLowerCase()}.webp`"
      width="2160"
      height="840"
      :alt="`Feather’s home page in the ${t} theme`"
      loading="lazy"
    />
  </div>
</template>

<style scoped>
/* Where one theme ends and the next starts */
@property --cut-1 {
  syntax: '<percentage>';
  inherits: true;
  initial-value: 27%;
}
@property --cut-2 {
  syntax: '<percentage>';
  inherits: true;
  initial-value: 51%;
}
@property --cut-3 {
  syntax: '<percentage>';
  inherits: true;
  initial-value: 75%;
}

.slices {
  display: grid;
  aspect-ratio: 2160 / 840;
  transition:
    --cut-1 0.6s var(--ease),
    --cut-2 0.6s var(--ease),
    --cut-3 0.6s var(--ease);
}

img {
  --slant: 3%;
  grid-area: 1 / 1;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 0 0;
  clip-path: polygon(
    calc(var(--from) + var(--slant)) 0,
    calc(var(--to) + var(--slant)) 0,
    calc(var(--to) - var(--slant)) 100%,
    calc(var(--from) - var(--slant)) 100%
  );
}

img:nth-child(1) {
  --from: -10%;
  --to: var(--cut-1);
}
img:nth-child(2) {
  --from: var(--cut-1);
  --to: var(--cut-2);
}
img:nth-child(3) {
  --from: var(--cut-2);
  --to: var(--cut-3);
}
img:nth-child(4) {
  --from: var(--cut-3);
  --to: 110%;
}

/* the one under the mouse opens */
.slices:has(img:nth-child(1):hover) {
  --cut-1: 88%;
  --cut-2: 92%;
  --cut-3: 96%;
}
.slices:has(img:nth-child(2):hover) {
  --cut-1: 4%;
  --cut-2: 92%;
  --cut-3: 96%;
}
.slices:has(img:nth-child(3):hover) {
  --cut-1: 4%;
  --cut-2: 8%;
  --cut-3: 96%;
}
.slices:has(img:nth-child(4):hover) {
  --cut-1: 4%;
  --cut-2: 8%;
  --cut-3: 12%;
}

@media (max-width: 640px) {
  .slices {
    aspect-ratio: 1;
  }
}
</style>
