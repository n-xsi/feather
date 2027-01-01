<script setup lang="ts">
import type { RepoFile } from '~~/server/api/arch.get'

const { data: files } = await useFetch<RepoFile[]>('/api/arch', { key: 'arch' })
useSeoMeta({ title: 'Feather on Arch Linux', description: 'The pacman repository for Feather, and how to add it.' })

const FINGERPRINT = '7B1F46E6E346B78F6077202010F1A67E9ECF2D3C'
const fingerprint = FINGERPRINT.replace(/(.{4})/g, '$1 ').trim()

// joined with &&, or sudo's prompt eats the next pasted line
const install = `curl -fsSL ${SITE_URL}/arch.asc | sudo pacman-key --add - &&
sudo pacman-key --lsign-key ${FINGERPRINT} &&
printf '\\n[feather]\\nServer = ${SITE_URL}/arch/$arch\\n' | sudo tee -a /etc/pacman.conf &&
sudo pacman -Syu feather-player-bin`
</script>

<template>
  <div class="light page">
    <div class="wrap">
      <h1>Arch Linux</h1>

      <section class="entry">
        <h2>Installing</h2>
        <div>
          <p>There’s a signed pacman repository. To add it and install Feather:</p>
          <CopyCode :text="install" what="the commands" />
          <p>
            The first two lines trust the signing key, the third adds the repository to <code>/etc/pacman.conf</code>.
            New versions then come with <code>pacman -Syu</code>, and Feather doesn’t update itself.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Building it yourself</h2>
        <div>
          <p>
            Clone the <a :href="REPO_URL">repository</a> and run <code>makepkg -si</code> in
            <code>packaging/arch</code>.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Removing it</h2>
        <div>
          <p>
            <code>sudo pacman -Rs feather-player-bin</code>, and delete the <code>[feather]</code> lines from
            <code>/etc/pacman.conf</code>.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Signing key</h2>
        <div>
          <p>
            <a href="/arch.asc">arch.asc</a>, fingerprint <code class="print">{{ fingerprint }}</code>
          </p>
        </div>
      </section>

      <section v-if="files?.length" class="entry">
        <h2>Files</h2>
        <div><ArchFiles :files="files" /></div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.print {
  word-spacing: -0.2em;
}
</style>
