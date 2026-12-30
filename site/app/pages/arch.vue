<script setup lang="ts">
import type { RepoFile } from '~~/server/api/arch.get'

const { data: files } = await useFetch<RepoFile[]>('/api/arch', { key: 'arch' })
useHead({ title: 'Resona on Arch Linux' })

const FINGERPRINT = '7B1F46E6E346B78F6077202010F1A67E9ECF2D3C'
const steps = [
  {
    title: 'Trust the signing key',
    text: 'Every package and the repository index are signed with Resona’s packaging key. Add it to pacman’s keyring once:',
    code: `curl -fsSL https://resona.nxsi.dev/arch.asc | sudo pacman-key --add -\nsudo pacman-key --lsign-key ${FINGERPRINT}`,
  },
  {
    title: 'Add the repository',
    text: 'This adds it to the end of /etc/pacman.conf:',
    code: "printf '\\n[resona]\\nServer = https://resona.nxsi.dev/arch/$arch\\n' | sudo tee -a /etc/pacman.conf",
  },
  {
    title: 'Install',
    text: 'Then install Resona like any other package:',
    code: 'sudo pacman -Syu resona-bin',
  },
]

const fingerprint = FINGERPRINT.replace(/(.{4})/g, '$1 ').trim()
const size = (n: number) => (n >= 1_048_576 ? megabytes(n) : `${Math.max(1, Math.round(n / 1024))} KB`)
</script>

<template>
  <div class="wrap page">
    <h1>Arch Linux</h1>
    <p class="lede">
      Resona has its own signed pacman repository. Add it once, and pacman installs Resona and keeps it up to date with
      the rest of your system.
    </p>

    <ol>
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
          <code>sudo pacman -Syu</code> brings new versions as they’re released. Installed this way, Resona leaves
          updating to pacman.
        </dd>
      </div>
      <div>
        <dt>Signing key</dt>
        <dd>
          <a href="/arch.asc">arch.asc</a>, fingerprint <code class="print">{{ fingerprint }}</code
          >. It only signs Resona’s packages.
        </dd>
      </div>
      <div>
        <dt>From source</dt>
        <dd>
          Rather build it yourself? <code>packaging/arch/PKGBUILD</code> in the
          <a href="https://github.com/n-xsi/resona/tree/main/packaging/arch">repository</a> builds your checkout and
          installs it with <code>makepkg -si</code>.
        </dd>
      </div>
      <div v-if="files?.length">
        <dt>Files, x86_64</dt>
        <dd>
          <table>
            <thead class="sr">
              <tr>
                <th>Name</th>
                <th>Size</th>
                <th>Updated</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="f in files" :key="f.name">
                <td>
                  <a :href="`/arch/x86_64/${f.name}`"
                    ><code>{{ f.name }}</code></a
                  >
                </td>
                <td class="num">{{ size(f.size) }}</td>
                <td class="num">{{ shortDate(f.updated) }}</td>
              </tr>
            </tbody>
          </table>
        </dd>
      </div>
    </dl>
  </div>
</template>

<style scoped>
ol {
  display: grid;
  gap: 2.5rem;
  max-width: 58rem;
  margin-top: 3.5rem;
  counter-reset: step;
}

ol li {
  position: relative;
  padding-left: 2.5rem;
  counter-increment: step;
}

ol li::before {
  content: counter(step);
  position: absolute;
  left: 0;
  color: var(--faint);
  font-size: 1.375rem;
  font-weight: 650;
  line-height: 1.3;
}

ol h2 {
  font-size: 1.375rem;
  line-height: 1.3;
  letter-spacing: -0.014em;
}

ol p {
  margin: 0.3rem 0 0.9rem;
  color: var(--dim);
}

dl {
  display: grid;
  gap: 2rem;
  margin-top: 4.5rem;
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

table {
  width: 100%;
  border-collapse: collapse;
}

td {
  padding: 0 0 0.55rem;
  vertical-align: top;
}

td a {
  text-decoration: none;
}

td a:hover {
  text-decoration: underline;
}

td code {
  color: var(--text);
  overflow-wrap: anywhere;
}

td + td {
  padding-left: 1.5rem;
  text-align: right;
  white-space: nowrap;
}

@media (max-width: 760px) {
  ol li {
    padding-left: 0;
  }
  ol li::before {
    position: static;
    float: left;
    margin-right: 0.75rem;
  }
  dl > div {
    grid-template-columns: minmax(0, 1fr);
    gap: 0.25rem;
  }
  td:last-child {
    display: none;
  }
}
</style>
