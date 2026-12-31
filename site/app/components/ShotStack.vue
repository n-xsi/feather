<!-- Pictures of the app's window in one place. The one with the class "on" is shown, and fades in over the last one:
     --time and --curve say how. -->
<template>
  <div class="pan">
    <div class="shots"><slot /></div>
  </div>
</template>

<style scoped>
.shots {
  display: grid;
  aspect-ratio: 1440 / 900;
  border-radius: var(--r-panel);
  background: var(--frame);
  overflow: hidden;
}

:slotted(img) {
  grid-area: 1 / 1;
  width: 100%;
  opacity: 0;
  visibility: hidden;
  transition:
    opacity 0s var(--time),
    visibility 0s var(--time);
}

:slotted(img.on) {
  z-index: 1;
  opacity: 1;
  visibility: visible;
  transition: opacity var(--time) var(--curve);
}

/* On a phone the window is wider than the screen, to be readable: it slides sideways. */
@media (max-width: 640px) {
  .pan {
    margin-inline: calc(-1 * var(--gutter));
    padding-inline: var(--gutter);
    overflow-x: auto;
    scrollbar-width: none;
  }
  .shots {
    width: 640px;
  }
}
</style>
