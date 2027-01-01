<p align="center">
  <img src="assets/icon.png" width="96" alt="">
</p>

<h1 align="center">Feather</h1>

<p align="center">
  A light Spotify client for Windows, macOS and Linux
</p>

<p align="center">
  <a href="https://feather.nxsi.dev">Website</a> |
  <a href="https://github.com/n-xsi/feather/releases/latest">Download</a> |
  <a href="CHANGELOG.md">Changelog</a>
</p>

![Home](docs/screenshots/home.webp)

Feather is written in Rust. It gets your library from Spotify's Web API and plays through Soloist,
Spotify's own player without a window. You don't need the Spotify app, but you do need Spotify Premium.

It was called Resona before 0.6.0. It's not affiliated with Spotify.

## Features

- The window takes its colours from the cover. You can pick or make a theme instead, and there's a
  frosted glass style.
- Playlists, albums, artists and Liked Songs in a sidebar you can filter, sort, pin to and fold up
- Reorder playlists by dragging, add and remove songs
- Every song an artist is on, in one list with a filter
- Lyrics from [LRCLIB](https://lrclib.net) and [Unison](https://unison.betterlyrics.org), word by word
  if they have it. Arabic and Hebrew run right to left.
- Full-screen player with the lyrics or the queue
- Your own MP3, FLAC, M4A, AAC, OGG and WAV files, in the same queue as everything else
- Similar songs play when your music ends
- Everything you've played and when. It's only saved on your PC, and not at all in private mode.
- Lossless audio, up to 24-bit/44.1 kHz. Spotify decides the quality, so there's no setting for it.
- Updates from this repository when you click, or on its own if you want that

There are no podcasts, audiobooks, videos, offline downloads, crossfade or equalizer, and the media keys
don't work on Windows.

| | |
|---|---|
| ![Playlist](docs/screenshots/playlist.webp) | ![Artist](docs/screenshots/artist.webp) |
| ![Full screen](docs/screenshots/full-screen.webp) | ![Frosted glass](docs/screenshots/glass.webp) |

Covers and artist photos belong to their owners.

## Install

Everything is in the [latest release](https://github.com/n-xsi/feather/releases/latest).

### Windows

Windows 10 or 11, 64-bit. Run `feather-<version>-setup.exe`. It installs to
`%LOCALAPPDATA%\Programs\Feather` and doesn't need admin rights. The zip has the same `feather.exe`
without the installer.

It isn't signed, so SmartScreen stops it. Click **More info**, then **Run anyway**.

### macOS

Apple silicon and macOS 13 or newer. Spotify has no player for Intel Macs. Open
`feather-<version>-macos.dmg` and drag Feather to Applications.

It isn't notarized, so macOS blocks it the first time. Go to **System Settings > Privacy & Security**,
scroll down and click **Open Anyway**. When macOS asks if Feather can find devices on your local
network, allow it, or the Spotify app on your phone won't see the player.

### Linux

64-bit, with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36), X11 or Wayland, and PipeWire or
PulseAudio. Unzip `feather-<version>-linux.zip` and run `./feather-player`. It's not just `feather`
because that's [Feather Wallet](https://featherwallet.org).

To have it in your app menu:

```sh
install -Dm755 feather-player ~/.local/bin/feather-player
install -Dm644 feather-player.desktop ~/.local/share/applications/feather-player.desktop
install -Dm644 feather-player.png ~/.local/share/icons/hicolor/256x256/apps/feather-player.png
```

Delete those three files to remove it.

### Arch Linux

```sh
curl -fsSL https://feather.nxsi.dev/arch.asc | sudo pacman-key --add - &&
sudo pacman-key --lsign-key 7B1F46E6E346B78F6077202010F1A67E9ECF2D3C &&
printf '\n[feather]\nServer = https://feather.nxsi.dev/arch/$arch\n' | sudo tee -a /etc/pacman.conf &&
sudo pacman -Syu feather-player-bin
```

This trusts the signing key, adds the repository to `/etc/pacman.conf` and installs Feather. Updates
come with `pacman -Syu`. If you still have it as `[resona]`, you can leave that.

To build it yourself, run `makepkg -si` in `packaging/arch`.

## Setup

### Developer app

Spotify lets an app like this have six users at most, so everyone has to make their own. Your account
needs Premium for it and can only have one app. If you already made one, use that.

1. Log in to the [Spotify developer dashboard](https://developer.spotify.com/dashboard) and click
   **Create app**. The name and description don't matter.
2. Add `http://127.0.0.1:8898/login` as the redirect URI.
3. Tick **Web API**, accept the terms and save.
4. Open the app's settings and copy the **Client ID** into Feather.
5. Click **Continue with Spotify** and approve it in your browser.

### Player

1. In Feather, open **Settings > Playback** and click **Get a key**. That opens Spotify's page for
   Soloist. Create a key and paste it into Feather, which then downloads Soloist.
2. Open Spotify on your phone or another computer, tap the devices icon and pick **Feather**. You only
   have to do it once.

### Spotify's home page

Spotify's own playlists (Daily Mix, Discover Weekly, New Music Friday), artist banners and lyrics aren't
open to other apps, and neither are the songs it plays when your music ends. To get them, click
**Connect** on Home. That's a second sign-in, with the ID of Spotify's desktop app. Without it, similar
songs are picked from public playlists with the same artists.

Spotify doesn't support this. It can stop working at any time, and Spotify could act against your
account. It's off until you connect it, and **Disconnect** in **Settings > Account** deletes the sign-in.

## Shortcuts

You can change all of them in **Settings > Shortcuts**. On a Mac it's <kbd>⌘</kbd> instead of
<kbd>Ctrl</kbd>.

| | |
|---|---|
| <kbd>Space</kbd> | Play, pause |
| <kbd>Ctrl</kbd> <kbd>→</kbd>, <kbd>Ctrl</kbd> <kbd>←</kbd> | Next, previous |
| <kbd>Shift</kbd> <kbd>→</kbd>, <kbd>Shift</kbd> <kbd>←</kbd> | Skip 10 seconds |
| <kbd>Ctrl</kbd> <kbd>↑</kbd>, <kbd>Ctrl</kbd> <kbd>↓</kbd> | Volume |
| <kbd>M</kbd> | Mute |
| <kbd>Ctrl</kbd> <kbd>S</kbd> | Shuffle |
| <kbd>Ctrl</kbd> <kbd>R</kbd> | Repeat |
| <kbd>Ctrl</kbd> <kbd>L</kbd> | Like the song |
| <kbd>Ctrl</kbd> <kbd>K</kbd> | Search |
| <kbd>Alt</kbd> <kbd>←</kbd>, <kbd>Alt</kbd> <kbd>→</kbd> | Back, forward (<kbd>⌘</kbd> <kbd>[</kbd> and <kbd>⌘</kbd> <kbd>]</kbd> on a Mac) |
| <kbd>Ctrl</kbd> <kbd>B</kbd> | Fold the sidebar |
| <kbd>Ctrl</kbd> <kbd>J</kbd> | Up next |
| <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>J</kbd> | Queue |
| <kbd>Ctrl</kbd> <kbd>H</kbd> | Recently played (<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>H</kbd> on a Mac) |
| <kbd>Ctrl</kbd> <kbd>Y</kbd> | Lyrics |
| <kbd>Ctrl</kbd> <kbd>F</kbd> | Full-screen player |
| <kbd>F11</kbd> | Full screen (<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>F</kbd> on a Mac) |
| <kbd>Ctrl</kbd> <kbd>,</kbd> | Settings |

## Files

| | Settings and sign-in | Cache and logs |
|---|---|---|
| Windows | `%APPDATA%\Feather` | `%LOCALAPPDATA%\Feather` |
| macOS | `~/Library/Application Support/feather-player` | `~/Library/Caches/feather-player` |
| Linux | `~/.config/feather-player` | `~/.cache/feather-player` |

If you've had it since before 0.6.0, the folders are still called `Resona`. To remove everything,
uninstall Feather and delete both.

Feather passes the Soloist key on to Soloist and doesn't save it. To find lyrics it sends the song's
title, artist, album and length to LRCLIB and Unison, and the song's Spotify ID to Unison.

## Building

You need [Rust](https://rustup.rs) 1.89 or newer.

```sh
git clone https://github.com/n-xsi/feather.git
cd feather
cargo run --release
```

On Linux you also need the ALSA and OpenSSL headers and pkg-config
(`sudo apt install libasound2-dev libssl-dev pkg-config`), on macOS the command line tools
(`xcode-select --install`).

The source layout, the preview mode and how to build the installers are in
[docs/development.md](docs/development.md).

Issues and pull requests are welcome. Please run `cargo fmt` and `cargo test` first.

## License

[MIT](LICENSE)
