<template>
  <div class="site">
    <a class="btn skip" href="#main">Skip to the page</a>
    <SiteHeader />
    <main id="main" tabindex="-1">
      <slot />
    </main>
    <SiteFooter />
  </div>
</template>

<style scoped>
/* On a short page the footer still ends the window. */
.site {
  display: flex;
  flex-direction: column;
  min-height: 100svh;
}

main {
  flex: 1 0 auto;
}

.skip {
  position: fixed;
  top: 12px;
  left: 12px;
  z-index: 20;
  translate: 0 -200%;
}

.skip:focus {
  translate: none;
}
</style>
