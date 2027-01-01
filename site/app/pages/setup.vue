<script setup lang="ts">
useSeoMeta({ title: 'Setting up Feather', description: 'How to install Feather and connect it to Spotify.' })

const folders = [
  { system: 'Windows', settings: '%APPDATA%\\Feather', cache: '%LOCALAPPDATA%\\Feather' },
  {
    system: 'Mac',
    settings: '~/Library/Application Support/feather-player',
    cache: '~/Library/Caches/feather-player',
  },
  { system: 'Linux', settings: '~/.config/feather-player', cache: '~/.cache/feather-player' },
]
</script>

<template>
  <div class="light page">
    <div class="wrap">
      <h1>Setup</h1>

      <section class="entry">
        <h2>Windows</h2>
        <div>
          <p>
            Run the installer. Windows will say it protected your PC, because the installer isn’t signed. Click
            <strong>More info</strong>, then <strong>Run anyway</strong>. You don’t need to be an administrator.
          </p>
          <p>The zip is the same program without the installer. Unpack it anywhere and run <code>feather.exe</code>.</p>
        </div>
      </section>

      <section class="entry">
        <h2>Mac</h2>
        <div>
          <p>
            Open the disk image and drag Feather to Applications. macOS blocks it the first time you open it. Go to
            <strong>System Settings &gt; Privacy &amp; Security</strong>, scroll down and click
            <strong>Open Anyway</strong>.
          </p>
          <p>
            It will also ask if Feather can find devices on your local network. Allow that, or your phone won’t find the
            player.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Linux</h2>
        <div>
          <p>
            Unpack the zip and run <code>./feather-player</code>. It needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12,
            Fedora 36) and PipeWire or PulseAudio, and works on X11 and Wayland. The
            <a :href="`${REPO_URL}#linux`">README</a> has the commands that add it to your app menu.
          </p>
          <p>On Arch you can get it from a <NuxtLink to="/arch">pacman repository</NuxtLink>.</p>
        </div>
      </section>

      <section class="entry">
        <h2>Spotify developer app</h2>
        <div>
          <p>
            Spotify lets an app like this have six users at most, so everyone has to make their own. Your account needs
            Premium for it, and can only have one app. If you already made one there, use that and add the redirect URI.
          </p>
          <ol>
            <li>
              Go to the <a href="https://developer.spotify.com/dashboard">Spotify developer dashboard</a> and click
              <strong>Create app</strong>. The name and description don’t matter.
            </li>
            <li>
              Add this as the redirect URI:
              <CopyCode class="uri" text="http://127.0.0.1:8898/login" what="the redirect URI" />
            </li>
            <li>Tick <strong>Web API</strong>, accept the terms and save.</li>
            <li>
              Open the app’s settings, copy the <strong>Client ID</strong> into Feather and click
              <strong>Continue with Spotify</strong>.
            </li>
          </ol>
        </div>
      </section>

      <section class="entry">
        <h2>Player key</h2>
        <div>
          <p>
            In Feather, open <strong>Settings &gt; Playback</strong> and click <strong>Get a key</strong>. It takes you to
            Spotify’s page for Soloist. Create a key there and paste it into Feather, which then downloads Soloist.
          </p>
          <p>
            After that, open Spotify on your phone or another computer, tap the devices icon and pick
            <strong>Feather</strong>. You only have to do it once.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Spotify’s home page</h2>
        <div>
          <p>
            Spotify’s own playlists (Daily Mix, Discover Weekly, New Music Friday), artist banners and lyrics aren’t open
            to other apps, and neither are the songs it plays when your music ends. To get them, click
            <strong>Connect</strong> on Home. That’s a second sign-in, with the ID of Spotify’s desktop app. Without it,
            similar songs are picked from public playlists with the same artists.
          </p>
          <p>
            Spotify doesn’t support this. It can stop working at any time, and in the worst case Spotify could block your
            account, so it’s your call. <strong>Disconnect</strong> in <strong>Settings &gt; Account</strong> deletes the
            sign-in.
          </p>
        </div>
      </section>

      <section class="entry">
        <h2>Keyboard shortcuts</h2>
        <div>
          <p>All of these can be changed in <strong>Settings &gt; Shortcuts</strong>.</p>
          <ShortcutList />
        </div>
      </section>

      <section class="entry">
        <h2>Your data</h2>
        <div>
          <p>Your settings and sign-in are in the first folder, the cache and logs in the second.</p>
          <table>
            <tbody>
              <tr v-for="f in folders" :key="f.system">
                <th scope="row">{{ f.system }}</th>
                <td>
                  <code>{{ f.settings }}</code>
                </td>
                <td>
                  <code>{{ f.cache }}</code>
                </td>
              </tr>
            </tbody>
          </table>
          <p>
            If you installed it back when it was called Resona, the folders still have that name. To remove everything,
            uninstall Feather and delete both.
          </p>
          <p>
            Feather talks to Spotify, to LRCLIB and Unison when it looks for lyrics, and to GitHub when it checks for
            updates.
          </p>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
ol {
  display: grid;
  gap: 0.5rem;
}

.uri {
  width: fit-content;
  max-width: 100%;
  margin: 0.5rem 0;
}

table {
  border-collapse: collapse;
  text-align: left;
}

th {
  font-weight: 600;
}

th,
td {
  padding: 0.2rem 2rem 0.2rem 0;
}

@media (max-width: 720px) {
  tr,
  th,
  td {
    display: block;
    padding: 0;
  }
  tr + tr {
    margin-top: 0.6rem;
  }
}
</style>
