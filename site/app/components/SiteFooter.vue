<template>
  <footer class="light">
    <div class="wrap row">
      <p>Made by <a href="https://nxsi.dev">nxsi</a>. MIT license. Not affiliated with Spotify.</p>
      <ul>
        <li><a :href="REPO_URL">Source code</a></li>
        <li><a :href="`${REPO_URL}/releases`">All releases</a></li>
        <li><a :href="`${REPO_URL}/issues`">Report a problem</a></li>
      </ul>
      <p>Album covers and artist photos belong to their owners.</p>
    </div>
  </footer>
</template>

<style scoped>
footer {
  padding: 5.5rem 0 2.25rem;
  color: var(--dim);
  font-size: 0.9375rem;
  isolation: auto;
}

/* reaches up behind the end of the page */
footer::before {
  top: -26rem;
  background:
    radial-gradient(60vw 460px at 96% 104%, color-mix(in oklab, var(--cover-2) 62%, transparent), transparent),
    radial-gradient(54vw 480px at 0% 96%, color-mix(in oklab, var(--cover-1) 54%, transparent), transparent),
    color-mix(in oklab, var(--cover-1) 20%, var(--page));
}

footer::after {
  inset: calc(-26rem - 1px) 0 auto;
  height: 341px;
  background: linear-gradient(var(--fade));
}

.row {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0.25rem 3rem;
}

ul {
  display: flex;
  flex-wrap: wrap;
  gap: 0 1.5rem;
  padding: 0;
  list-style: none;
}
</style>
