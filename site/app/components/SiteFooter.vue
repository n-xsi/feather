<template>
  <footer class="foot">
    <div class="wrap foot-row">
      <div class="small">
        <p>
          Feather is free and open source under the MIT license. It’s an independent project, not affiliated with or
          endorsed by Spotify.
        </p>
        <p>Album covers, artist photos and lyrics belong to their owners.</p>
      </div>
      <ul>
        <li><a :href="REPO_URL">Source code</a></li>
        <li><a :href="`${REPO_URL}/releases`">All releases</a></li>
        <li><NuxtLink to="/changelog">Changelog</NuxtLink></li>
        <li><a :href="`${REPO_URL}/issues`">Report a problem</a></li>
      </ul>
    </div>
  </footer>
</template>

<style scoped>
.foot {
  margin-top: clamp(5rem, 4rem + 3vw, 7rem);
  padding: 2.5rem 0 3rem;
  background: var(--frame);
}

.foot-row {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 2rem 4rem;
}

.small {
  display: grid;
  gap: 0.6rem;
  max-width: 62ch;
  color: var(--faint);
  font-size: 0.94rem;
}

.foot ul {
  display: grid;
  grid-template-columns: auto auto;
  align-content: start;
  gap: 0.5rem 3rem;
}

.foot ul a {
  color: var(--dim);
  text-decoration: none;
}

.foot ul a:hover {
  color: var(--text);
}

@media (max-width: 640px) {
  .foot ul {
    column-gap: 2.5rem;
  }
}
</style>
