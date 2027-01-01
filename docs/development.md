# Development

## Source

```
src/
  config/        settings, data folders, cache
  model/         Spotify's data types
  lineup/        the play queue
  local/         music files from disk
  soloist/       installs, runs and talks to Soloist
  spotify/
    backend/     everything that isn't the UI runs in this task
    api/         Web API
    desktop/     Spotify's own services, for the second sign-in
    lyrics/      finds and parses lyrics
  ui/
    pages/
    sidebar/
    player/      bar at the bottom
    stage/       full-screen player
    lyrics/      synced lyrics
    settings/
    keybinds/
    theme/       fonts, colours, icons
    glass/       frosted glass
    onboarding/  sign-in and what's new
    widgets/
    preview/     sample data
  update/        updates from GitHub
  mpris/         media keys on Linux
  now_playing/   media keys on macOS
```

## Preview mode

`FEATHER_PREVIEW=<page>` starts with sample data and no account. It has its own data folder
(`Feather-preview`) and doesn't touch a real install.

```powershell
$env:FEATHER_PREVIEW = "home"; cargo run
```

Pages: `home`, `playlist`, `library`, `local`, `artist`, `album`, `search`, `settings`, `queue`,
`queue-page`, `history`, `profile`, `lyrics`, `lyrics-ar`, `full`, `full-queue`, `login`, `setup`,
`welcome`, `welcome-back`

Options, each starting with `FEATHER_PREVIEW_`:

| | |
|---|---|
| `ART` | folder of images to use as covers |
| `SONGS` | JSON like the cached home page (`recent`, `top_tracks`, `all_time`, `top_artists`, `albums`), for real songs |
| `BANNER` | image for the artist banner |
| `PICTURE` | image for the profile picture |
| `PRIVATE` | `1` turns private mode on |
| `SHELVES` | `1` adds shelves like Spotify's to Home |
| `TAB` | settings or artist tab |
| `THEME` | theme, by name |
| `GLASS` | `1` for frosted glass |
| `NEXT` | `similar` songs after the queue, or still `looking` for them |
| `REMOTE` | another device is playing, as `name\|kind` (`smartphone`, `speaker`, `computer`) |
| `UPDATE` | `ready` or `downloading` |
| `AT` | position in the song, in ms |
| `PAUSED` | `1` stops the song there |
| `IDLE` | `1` lets the full-screen controls hide |
| `SCROLL` | how far pages are scrolled |

Builds from a checkout never update themselves.

## Packaging

- Windows: [Inno Setup 6](https://jrsoftware.org/isinfo.php), then
  `iscc /DAppVersion=0.7.2 installer\feather.iss` after a release build. The setup file ends up in
  `target\installer`.
- macOS: `packaging/macos/bundle.sh` makes `target/release/Feather.app`, `packaging/macos/dmg.sh
  feather.dmg` the disk image.
- Arch: see `packaging/aur/README.md`.

## Fonts and icons

- [Figtree](https://github.com/erikdkennedy/figtree), plus a copy with digits of equal width
  (`assets/fonts/mkdigits.py`)
- The logo is drawn as a font made from `assets/mark.svg` and `assets/logo.svg` (`assets/fonts/mkmark.py`).
  Its lettering is [Outfit](https://github.com/Outfitio/Outfit-Fonts).
- Full screen uses Segoe UI on Windows and [Inter](https://rsms.me/inter/) elsewhere.
- Icons are Segoe Fluent on Windows. Elsewhere it's [Phosphor](https://phosphoricons.com) at the same
  code points (`assets/linux/mkicons.py`). `FEATHER_BUNDLED_FONTS=assets\linux` shows that on Windows.
- `assets/mkicon.py` makes the app icons, `installer/mkimages.py` the installer's pictures.
