<template>
  <section id="usage" class="wrap section usage">
    <div class="usage-text">
      <h2>Lighter than the Spotify app</h2>
      <p class="lede">
        The official app is a web browser underneath. Feather is a single program that draws itself on the graphics
        card, and while it’s minimized only the player keeps running.
      </p>
      <p class="method">
        Measured on one PC (Ryzen 7 7700X, 32 GB, Windows 11) with Feather 0.4.2 and Spotify 1.3.13, each playing the
        same song, then paused and minimized, for a minute each. Memory is Task Manager’s figure, summed over each app’s
        processes, with Feather’s player included. Both used under 0.3% of the CPU. Your numbers will vary.
      </p>
    </div>
    <UsageChart />
  </section>
</template>

<style scoped>
.usage {
  display: grid;
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
  gap: 2rem var(--column-gap);
}

.usage-text {
  display: flex;
  flex-direction: column;
}

.method {
  max-width: 62ch;
  margin-top: auto;
  padding-top: 1.5rem;
  color: var(--faint);
  font-size: 0.875rem;
  line-height: 1.55;
}

@media (max-width: 980px) {
  .usage {
    grid-template-columns: minmax(0, 1fr);
  }
  .method {
    order: 1;
  }
}
</style>
