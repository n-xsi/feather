<!-- The record at the top of the app's sidebar, in the colour of what's playing (`mark` in src/ui/widgets.rs). -->
<template>
  <svg viewBox="0 0 100 100" aria-hidden="true">
    <circle cx="50" cy="50" r="50" fill="var(--live)" />
    <circle cx="50" cy="50" r="40" fill="var(--groove)" />
    <circle cx="50" cy="50" r="17" fill="var(--page)" />
  </svg>
</template>

<style scoped>
svg {
  display: block;
  flex: none;
}
</style>
