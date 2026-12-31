<p align="center">
  <img src="assets/icon.png" width="96" alt="Feather icon">
</p>

<h1 align="center">Feather</h1>

<p align="center">
  A light, native Spotify client for Windows, macOS and Linux, with synced lyrics and local file playback.
</p>

<p align="center">
  <a href="https://feather.nxsi.dev">Website</a> ·
  <a href="https://github.com/n-xsi/feather/releases/latest">Download</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#building-from-source">Build from source</a>
</p>

![Home](docs/screenshots/home.webp)

Feather is a small desktop app written in Rust. It browses your Spotify library through the Web
API and plays audio through **Spotify Soloist**, Spotify's official headless player, so the
Spotify app doesn't need to be running.

> [!NOTE]
> Feather is an independent project. It is not affiliated with or endorsed by Spotify.
> Playback requires a **Spotify Premium** account.

## Features

- **A window in the colours of your music**: black, white and grey, until a song plays. Then
  everything around the page takes its tint from the cover, and the text stays just as easy to read
  over any of them.
- **Or in your own**: under **Settings → Customization**, the colours can stay with a theme
  instead (Graphite, Midnight, Forest, Ember, or ones you make), and panels can be solid or
  **frosted glass**.
- **Your whole library**: playlists, saved albums, followed artists and Liked Songs on one page,
  and in a sidebar you can filter, sort, pin to, and collapse into a slim rail
  (<kbd>Ctrl</kbd>+<kbd>B</kbd>).
- **Edit your playlists**: drag songs to reorder them, remove them, or right-click any song to
  add it to a playlist.
- **Home**: the songs you have on repeat, then shelves of recently played, top artists and saved
  albums, with shortcuts to the places you were just listening beside them. Spotify's own shelves
  and the playlists it makes for you can be there too ([optional](#spotifys-own-home-page-optional)).
- **Artist pages** with popular songs, their latest release, every song they're on and their
  whole discography.
- **Synced lyrics**, word by word where they exist, from [LRCLIB](https://lrclib.net) and
  [Unison](https://unison.betterlyrics.org). Right-to-left lyrics (Arabic, Hebrew, ...) are laid
  out correctly.
- **A full-screen player** over an animated gradient of the cover's colours, with the lyrics or
  what's next beside the cover. Its buttons leave while the mouse is at rest.
- **Local files**: add folders of MP3, FLAC, M4A/AAC, OGG or WAV files and play them in the same
  queue as Spotify tracks. Tags and embedded cover art are read automatically.
- **A real queue**: add to queue, play next, shuffle, repeat, and an up-next list that always
  shows what will actually play, plus a full queue page to manage it: drag songs to reorder
  them, move songs from the list into your queue, skip or remove them. A song played on its own
  is followed by a radio of similar songs.
- **Listening history**: a Recently played page with every song you've played in Feather,
  grouped by day and searchable, starting with your last 50 plays on Spotify. It stays on your
  PC.
- **Small and quick**: a single executable, GPU-drawn UI, cover art and library data cached on
  disk so it opens instantly.
- **Updates when you say so**: Feather tells you when a new version is out, and one click
  downloads it from this repository's releases, checks it against its published SHA-256 and
  installs it. In **Settings → Updates** you can have updates install on their own instead, or
  turn the check off.

| | |
|---|---|
| ![Playlist](docs/screenshots/playlist.webp) | ![Lyrics](docs/screenshots/lyrics.webp) |
| ![Library](docs/screenshots/library.webp) | ![Local files](docs/screenshots/local.webp) |

Album covers and artist photos in these pictures belong to their owners.

## Getting started

### 1. Install

Had Resona? That was this app's name before 0.6.0. Update as usual: your settings, sign-in and
history stay.

**Windows.** Download the setup file (`feather-<version>-setup.exe`) from the
[latest release](https://github.com/n-xsi/feather/releases/latest) and run it. It installs Feather
for your user account (no admin rights needed) to `%LOCALAPPDATA%\Programs\Feather`, with a Start
menu shortcut, an optional desktop shortcut, and an uninstaller in **Settings → Apps**.

Prefer not to install? The release's `.zip` has the same `feather.exe`, which runs from any
folder. Either way, Feather tells you when there's a new version.

Windows 10 or 11 (64-bit) is required. The installer isn't code-signed, so Windows SmartScreen may
ask you to confirm: click **More info → Run anyway**.

**macOS.** Download `feather-<version>-macos.dmg` from the
[latest release](https://github.com/n-xsi/feather/releases/latest), open it and drag **Feather** to
the Applications folder beside it. You need a Mac with Apple silicon and macOS 13 or newer
(Spotify has no player for Intel Macs).

The app isn't notarized by Apple, so macOS stops it the first time: open **System Settings →
Privacy & Security**, scroll down and click **Open Anyway**. When macOS asks whether Feather may find
devices on your local network, allow it: that's how the Spotify app on your phone sees the player.

The media keys, Control Center and AirPods control Feather, also while its window is
minimized. Taking an AirPod out pauses, and so do wireless headphones that disconnect.

**Linux.** Download `feather-<version>-linux.zip` from the
[latest release](https://github.com/n-xsi/feather/releases/latest), unzip it and run
`./feather-player`. (On Linux, the command `feather` is already
[Feather Wallet](https://featherwallet.org)'s.) Nothing needs installing. To have it in your app
menu, put the three files where your desktop looks for them:

```sh
install -Dm755 feather-player ~/.local/bin/feather-player
install -Dm644 feather-player.desktop ~/.local/share/applications/feather-player.desktop
install -Dm644 feather-player.png ~/.local/share/icons/hicolor/256x256/apps/feather-player.png
```

(`~/.local/bin` needs to be on your `PATH`, as it is on most distributions.) To remove it,
delete those three files.

**Arch Linux.** Feather has its own signed pacman repository, so pacman installs and updates it
like any other package ([feather.nxsi.dev/arch](https://feather.nxsi.dev/arch) has the same steps).
Paste this once: it trusts the repository's signing key, adds the repository to
`/etc/pacman.conf`, and installs Feather along with any system updates.

```sh
curl -fsSL https://feather.nxsi.dev/arch.asc | sudo pacman-key --add - &&
sudo pacman-key --lsign-key 7B1F46E6E346B78F6077202010F1A67E9ECF2D3C &&
printf '\n[feather]\nServer = https://feather.nxsi.dev/arch/$arch\n' | sudo tee -a /etc/pacman.conf &&
sudo pacman -Syu feather-player-bin
```

Updates come with `sudo pacman -Syu`, and Feather leaves updating to pacman. To remove it, run
`sudo pacman -Rs feather-player-bin` and delete the `[feather]` lines from `/etc/pacman.conf`.
(If you added the repository as `[resona]`, leave it: pacman swaps `resona-bin` for the new package
by itself.)

To build from source instead, `packaging/arch/PKGBUILD` builds your checkout and installs it
through pacman:

```sh
git clone https://github.com/n-xsi/feather.git
cd feather/packaging/arch
makepkg -si
```

Installed through pacman like this, Feather leaves updating to you (rebuild with `makepkg -si`
after a `git pull`).

You need 64-bit Linux with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later),
X11 or Wayland, and PipeWire or PulseAudio for sound.

Media keys, `playerctl` and your desktop's or bar's player controls work with Feather (over
MPRIS), also while its window is on another workspace. In narrow tiles the sidebar folds up and Up
next becomes a page of its own.

### 2. Connect your Spotify developer app

Spotify heavily rate-limits the shared app IDs that open-source clients use, so Feather signs in
with a free developer app of your own. This takes about a minute and only happens once.

1. Open the [Spotify developer dashboard](https://developer.spotify.com/dashboard) and log in.
2. Click **Create app**. Use any name and description, and add this Redirect URI:
   ```
   http://127.0.0.1:8898/login
   ```
3. Under *Which API/SDKs are you planning to use?* tick **Web API**, accept the terms and save.
4. Open the app's **Settings**, copy the **Client ID** and paste it into Feather.
5. Click **Continue with Spotify** and approve Feather in your browser.

The Client ID isn't a secret; it is only used to sign in.

#### Spotify's own home page (optional)

Spotify doesn't let apps like yours see its home page, the playlists it makes (Daily Mix, Discover
Weekly, ...), artist banners or its lyrics. To get them, click **Connect** on Home or in
**Settings → Account**. This is a second sign-in, made with the ID of Spotify's desktop app, and
Feather then asks the services that app uses.

Spotify doesn't document or support this for other apps. It can stop working at any time, and
Spotify could act against accounts that use it. Feather never does it unless you click Connect,
and **Disconnect** deletes the sign-in.

### 3. Set up the player

1. In Feather, open **Settings → Playback** and click **Get a key** next to *Soloist key*. This
   opens Spotify's Soloist page in your developer dashboard (Premium accounts only). Create a key
   and paste it into Feather.
2. Feather downloads Soloist from Spotify and starts it in the background.
3. Pair it once: open Spotify on your phone or another computer, tap the devices icon and
   pick **Feather**.

That's it. From now on Feather starts the player by itself and keeps it up to date.

## Keyboard shortcuts

Every shortcut can be changed in **Settings → Shortcuts**: click one and press the new keys. These
are the defaults (on a Mac, <kbd>⌘</kbd> takes the place of <kbd>Ctrl</kbd>):

| Keys | Action |
|---|---|
| <kbd>Space</kbd> | Play / pause |
| <kbd>Ctrl</kbd>+<kbd>→</kbd> / <kbd>Ctrl</kbd>+<kbd>←</kbd> | Next / previous track |
| <kbd>Shift</kbd>+<kbd>→</kbd> / <kbd>Shift</kbd>+<kbd>←</kbd> | Skip forward / back 10 seconds |
| <kbd>Ctrl</kbd>+<kbd>↑</kbd> / <kbd>Ctrl</kbd>+<kbd>↓</kbd> | Volume up / down |
| <kbd>M</kbd> | Mute / unmute |
| <kbd>Ctrl</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>R</kbd> | Shuffle / repeat |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Like the current song |
| <kbd>Ctrl</kbd>+<kbd>K</kbd> | Search |
| <kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>Alt</kbd>+<kbd>→</kbd> | Back / forward (mouse side buttons work too) |
| <kbd>Ctrl</kbd>+<kbd>B</kbd> | Collapse or expand the sidebar |
| <kbd>Ctrl</kbd>+<kbd>J</kbd> | Show or hide up next |
| <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Lyrics |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | Full-screen player (<kbd>Esc</kbd> leaves it) |
| <kbd>F11</kbd> | Full screen |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Settings |

On a Mac, back and forward are <kbd>⌘</kbd><kbd>[</kbd> and <kbd>⌘</kbd><kbd>]</kbd>, and full screen
is <kbd>⇧</kbd><kbd>⌘</kbd><kbd>F</kbd>.

## Audio quality

Spotify decides the streaming quality, and Feather has no setting for it: Spotify's player
(Soloist) streams lossless, up to 24-bit/44.1 kHz, for Premium accounts. Local FLAC, ALAC and WAV
files play in full quality.

## Where your data lives

| What | Windows | macOS | Linux |
|---|---|---|---|
| Settings and sign-in | `%APPDATA%\Feather` | `~/Library/Application Support/feather-player` | `~/.config/feather-player` |
| Caches (audio, cover art, library data) and logs | `%LOCALAPPDATA%\Feather` | `~/Library/Caches/feather-player` | `~/.cache/feather-player` |

If you had the app before 0.6.0, its folders are still called `Resona`.

Your Soloist key is handed straight to Soloist, which keeps it; Feather doesn't store it. To
remove everything, uninstall and delete both folders.

To find lyrics, Feather sends the song's title, artist, album and length to LRCLIB and Unison
(and its Spotify ID to Unison). Nothing about you is sent.

## Building from source

You need [Rust](https://rustup.rs) (stable, 1.89 or newer). On Linux, also install the ALSA and
OpenSSL headers and pkg-config (on Debian and Ubuntu: `sudo apt install libasound2-dev libssl-dev
pkg-config`). On macOS, install Xcode's command line tools (`xcode-select --install`).

```powershell
git clone https://github.com/n-xsi/feather.git
cd feather
cargo run --release
```

On macOS, `packaging/macos/bundle.sh` puts the release build in an app,
`target/release/Feather.app`, and `packaging/macos/dmg.sh feather.dmg` puts that in a disk image.

To build the installer, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run
`iscc /DAppVersion=0.5.0 installer\feather.iss` after a release build; the setup file lands in
`target\installer`. `installer/mkimages.py` redraws its images.

Feather's typeface is [Figtree](https://github.com/erikdkennedy/figtree). It's in `assets/fonts`
with its license, along with a copy whose digits are all equally wide, for times
(`assets/fonts/mkdigits.py` rebuilds it). The full-screen player uses Segoe UI. The app draws its
logo as letters too: `assets/fonts/mkmark.py` makes that font from `assets/mark.svg` and
`assets/logo.svg`. The name in the logo is set in [Outfit](https://github.com/Outfitio/Outfit-Fonts).

Linux and macOS have neither Segoe UI nor its icons, so there the full-screen player uses
[Inter](https://rsms.me/inter/), and icons come from `assets/linux/icons.ttf`:
[Phosphor](https://phosphoricons.com) icons placed at the Segoe Fluent code points the app uses on
Windows (`assets/linux/mkicons.py` rebuilds it). Both fonts' licenses are in `assets/linux`. To
preview the Linux look on Windows, set `FEATHER_BUNDLED_FONTS=assets\linux`.

### Preview mode

Set `FEATHER_PREVIEW` to start with sample data and no account, which is handy for working on
the interface. Values: `home`, `playlist`, `library`, `local`, `artist`, `album`, `search`,
`settings`, `queue`, `queue-page`, `history`, `lyrics`, `lyrics-ar`, `full`, `full-queue`, `login`,
`setup`, `welcome` (what new people see first) and `welcome-back` (the same for people who had
Resona). `FEATHER_PREVIEW_ART` can point to a folder of images to use as cover art,
`FEATHER_PREVIEW_BANNER` to a picture for the artist's banner, `FEATHER_PREVIEW_SHELVES=1` adds
shelves like Spotify's to Home, `FEATHER_PREVIEW_AT` plays from that point (in ms),
`FEATHER_PREVIEW_IDLE=1` lets the full-screen controls hide, `FEATHER_PREVIEW_REMOTE=name|kind`
shows another device playing (kind as Spotify names it: `smartphone`, `speaker`, `computer`, ...),
`FEATHER_PREVIEW_UPDATE=ready` or `downloading` shows the update prompts,
`FEATHER_PREVIEW_TAB` opens a settings tab, `FEATHER_PREVIEW_GLASS=1` turns on frosted glass and
`FEATHER_PREVIEW_THEME` picks a theme by name. `FEATHER_PREVIEW_SONGS` can point to a JSON file
shaped like Feather's cached home page (`recent`, `top_tracks`, `all_time`, `top_artists`,
`albums`) to show real songs instead of made-up ones.

```powershell
$env:FEATHER_PREVIEW = "home"; cargo run --release
```

Previews use their own data folder (`Feather-preview`) and never touch a real install. Builds run
from a source checkout never update themselves.

### Project layout

```
src/
  main.rs        window, graphics and logging
  config/        settings, data folders, JSON cache
  model/         Spotify's data types
  lineup/        the play queue
  local/         music files on this PC: finding, reading and playing them
  soloist/       installing, running and talking to Spotify Soloist
  spotify/
    messages.rs  what the interface and the backend tell each other
    backend/     the task that plays, saves and looks things up
    api/         Web API client
    auth.rs      sign-in
    desktop/     Spotify's own services, for the extra sign-in
    lyrics/      finding and reading lyrics
  ui/
    mod.rs       the app's state, and what happens in each frame
    pages/       home, library, playlists and albums, artists, search, queue, history, local files
    sidebar/     the library beside the page
    player/      the bar at the bottom
    stage/       the full-screen player
    lyrics/      lyrics that follow the song
    settings/    settings, with keybinds/ for the shortcuts
    theme/       fonts, colours and icons; tint.rs takes the colours from the cover, and
                 appearance.rs has the themes to pick instead
    glass/       the frosted glass style; surface.rs draws panels, solid or glass
    onboarding/  signing in, and what's new the first time a version runs
    widgets/     buttons, fields, menus and the like
    preview/     sample data for preview mode
  art.rs         cover art loader
  history.rs     listening history
  clock.rs       the time as a plain number
  trim.rs        hands memory back to Windows while the window is minimized
  update/        updates from GitHub Releases
  mpris/         media keys and desktop controls on Linux
  now_playing/   media keys, Control Center and headphones on macOS
assets/          the logo (mark.svg, and logo.svg with the name), the icons (generated by mkicon.py)
                 and fonts
```

## Contributing

Issues and pull requests are welcome. Please run `cargo fmt` and `cargo test` before opening a
pull request.

## License

[MIT](LICENSE)
