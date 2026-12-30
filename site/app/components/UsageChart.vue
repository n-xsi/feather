<script setup lang="ts">
// Measured on one PC (Ryzen 7 7700X, 32 GB, Windows 11): Resona 0.4.2 against the Spotify app
// 1.3.13, playing the same song, then paused and minimized, a minute each. Memory is Task
// Manager's figure (private working set) summed over each app's processes, Soloist included.
const usage = [
  { label: 'Memory while playing', resona: 160, spotify: 759 },
  { label: 'Memory while minimized', resona: 38, spotify: 728 },
  { label: 'Space on disk', resona: 56, spotify: 447 },
]
// Every bar is on the same scale: the longest one fills its row.
const most = Math.max(...usage.flatMap((u) => [u.resona, u.spotify]))
</script>

<template>
  <ul class="chart">
    <li v-for="u in usage" :key="u.label">
      <h3>{{ u.label }}</h3>
      <p class="ours">
        <span class="who">Resona</span>
        <span class="lane"><span class="bar" :style="{ '--part': u.resona / most }" />{{ u.resona }} MB</span>
      </p>
      <p>
        <span class="who">Spotify app</span>
        <span class="lane"><span class="bar" :style="{ '--part': u.spotify / most }" />{{ u.spotify }} MB</span>
      </p>
    </li>
  </ul>
</template>

<style scoped>
.chart {
  display: grid;
  gap: 2rem;
}

h3 {
  margin-bottom: 0.6rem;
}

p {
  display: grid;
  grid-template-columns: 6.2rem minmax(0, 1fr);
  align-items: center;
  color: var(--dim);
  line-height: 1.75rem;
}

.ours {
  color: var(--text);
  font-weight: 600;
}

/* The bar, then its value. The longest bar leaves room for the value. */
.lane {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.bar {
  flex: none;
  width: calc((100% - 5.4rem) * var(--part));
  height: 0.95rem;
  border-radius: 0 4px 4px 0;
  background: var(--other);
}

.ours .bar {
  background: var(--live);
}

@media (forced-colors: active) {
  .bar {
    forced-color-adjust: none;
    background: GrayText;
  }
  .ours .bar {
    background: CanvasText;
  }
}
</style>
