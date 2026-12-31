<script setup lang="ts">
import type { RepoFile } from '~~/server/api/arch.get'

const { data: files } = await useFetch<RepoFile[]>('/api/arch', { key: 'arch' })
useHead({ title: 'Feather on Arch Linux' })

const FINGERPRINT = '7B1F46E6E346B78F6077202010F1A67E9ECF2D3C'
const steps = [
  {
    title: 'Trust the signing key',
    text: 'Every package and the repository index are signed with Feather’s packaging key. Add it to pacman’s keyring once:',
    code: `curl -fsSL ${SITE_URL}/arch.asc | sudo pacman-key --add -\nsudo pacman-key --lsign-key ${FINGERPRINT}`,
  },
  {
    title: 'Add the repository',
    text: 'This adds it to the end of /etc/pacman.conf:',
    code: `printf '\\n[feather]\\nServer = ${SITE_URL}/arch/$arch\\n' |\n  sudo tee -a /etc/pacman.conf`,
  },
  {
    title: 'Install',
    text: 'Then install Feather like any other package:',
    code: 'sudo pacman -Syu feather-player-bin',
  },
]

const fingerprint = FINGERPRINT.replace(/(.{4})/g, '$1 ').trim()
</script>

<template>
  <div class="wrap page">
    <h1>Arch Linux</h1>
    <p class="lede">
      Feather has its own signed pacman repository. Add it once, and pacman installs Feather and keeps it up to date
      with the rest of your system.
    </p>

    <ol class="steps">
      <li v-for="s in steps" :key="s.title">
        <h2>{{ s.title }}</h2>
        <p>{{ s.text }}</p>
        <CopyCode :text="s.code" what="the command" />
      </li>
    </ol>

    <dl>
      <div>
        <dt>Updates</dt>
        <dd>
          <code>sudo pacman -Syu</code> brings new versions as they’re released. Installed this way, Feather leaves
          updating to pacman.
        </dd>
      </div>
      <div>
        <dt>Signing key</dt>
        <dd>
          <a href="/arch.asc">arch.asc</a>, fingerprint <code class="print">{{ fingerprint }}</code
          >. It only signs Feather’s packages.
        </dd>
      </div>
      <div>
        <dt>From source</dt>
        <dd>
          Rather build it yourself? <code>packaging/arch/PKGBUILD</code> in the
          <a :href="`${REPO_URL}/tree/main/packaging/arch`">repository</a> builds your checkout and
          installs it with <code>makepkg -si</code>.
        </dd>
      </div>
      <div v-if="files?.length">
        <dt>Files, x86_64</dt>
        <dd>
          <ArchFiles :files="files" />
        </dd>
      </div>
    </dl>
  </div>
</template>

<style scoped>
.steps {
  gap: 2rem;
  max-width: 56rem;
  margin-top: 2.5rem;
}

.steps li::before,
h2 {
  font-size: 1.2rem;
  line-height: 1.35;
}

h2 {
  letter-spacing: -0.014em;
}

.steps p {
  margin: 0.2rem 0 0.75rem;
  color: var(--dim);
}

dl {
  display: grid;
  gap: 1.5rem;
  margin-top: 3.5rem;
}

dl > div {
  display: grid;
  grid-template-columns: 9rem minmax(0, 1fr);
}

dt {
  font-weight: 650;
}

dd {
  max-width: 68ch;
  color: var(--dim);
}

.print {
  word-spacing: -0.2em;
}

@media (max-width: 760px) {
  .steps li {
    padding-left: 0;
  }
  .steps li::before {
    position: static;
    float: left;
    margin-right: 0.75rem;
  }
  dl > div {
    grid-template-columns: minmax(0, 1fr);
    gap: 0.25rem;
  }
}
</style>
