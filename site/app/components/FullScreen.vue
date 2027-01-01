<script setup lang="ts">
const song = useSong()
</script>

<template>
  <section>
    <div class="wrap">
      <h2>Full screen</h2>
      <p class="text">
        The cover, and next to it the queue or the lyrics. Lyrics come from LRCLIB and Unison, word by word if they have
        it, and Arabic and Hebrew run right to left. The controls hide when you stop moving the mouse.
      </p>
    </div>
    <div class="band">
      <div class="stage">
        <SongShot class="edges" :song="song" name="edges" alt="" :width="360" :height="95" />
        <SongShot
          class="picture"
          :song="song"
          name="full"
          alt="The full-screen player: a large cover with the title under it, and the queue beside it"
          :width="1440"
          :height="760"
          :widths="[1440, 2880]"
          sizes="(min-width: 1260px) 1440px, 115vw"
          :phone="[860, 1240]"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
section {
  container-type: inline-size;
}

.band {
  /* same as .wrap */
  --w: min(100cqw - 2 * var(--gutter), var(--wide));
  margin-top: 2.5rem;
  view-timeline: --band;
}

.stage {
  position: relative;
  overflow: hidden;
  background: #070607;
  transform-origin: top;
}

/* So wide that the cover starts where the text does. */
.picture,
.edges {
  position: relative;
  left: calc(50% + var(--w) * 0.019);
  width: calc(var(--w) * 1.2414);
  translate: -50%;
}

.picture {
  mask: linear-gradient(90deg, transparent, #000 6%, #000 94%, transparent);
}

/* the picture's edges, carried on to both sides */
.edges {
  position: absolute;
  top: 0;
  width: calc(var(--w) * 2.4828);
  height: 100%;
}

.edges :deep(img) {
  height: 100%;
}

@media (max-width: 640px) {
  .edges {
    display: none;
  }
  .picture {
    left: 0;
    width: 100%;
    translate: none;
    mask: none;
  }
}

/* starts as a window and fills the page while it scrolls in */
@media (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: view()) {
    .stage {
      animation: grow linear both;
      animation-timeline: --band;
      animation-range: entry 0% cover 40%;
    }
  }
}

@keyframes grow {
  from {
    scale: 0.8056;
    clip-path: inset(0 max(0px, 50% - var(--w) * 0.6207) round 17px);
  }
  to {
    scale: 1;
    clip-path: inset(0 0 round 0px);
  }
}
</style>
