# Changelog

## 0.7.6

- Feather asked you to pick it in Spotify for a few seconds on every start, even when it was already linked. It
  only asks now when it isn't.
- When the player loses its connection to Spotify, it says so and keeps trying.
- When you close Feather or log out, Spotify is told that nothing plays there anymore.

## 0.7.5

- Your picture at the top right has a menu now, with your profile, private mode and Log out. The profile shows
  your plan, your top songs this month and your top artists.
- Private mode keeps what you play out of Recently played, Jump back in and Last played. It only works in
  Feather, so Spotify still counts those songs.
- Windows: the icon in Task Manager, the Start menu and the taskbar could be blank after an update.
- Changing a setting could reset shuffle and the volume.

## 0.7.4

- The queue is down to two lists: your queue, and what's next from the album, playlist or song you played. It
  was hard to tell the old three apart.
- Similar songs are closer to what you played. They used to be mixed with your own top songs.
- They also play when an album or playlist ends. The music used to stop there. The setting is called Autoplay
  now, it was Radio.
- A song from History is followed by similar songs, not by the rest of your history.
- Spotify's own playlists, like New Music Friday and Discover Weekly, show up in your library and in search.
  Home has two more rows, with new releases. You need to have Spotify's home page connected for these, in
  Settings > Account.

## 0.7.3

- Artist pages: when songs failed to load, All songs stayed empty for a day. It says why now, and tries again
  when you open it.
- Reworded the setup on the first start, the settings and a few other texts.

## 0.7.2

- Discography: albums, singles, compilations and so on are tabs now, not a dropdown.
- Moved the logo, search bar and window buttons up. There was too much empty space above them.
- Windows: opening Feather while it's already running shows the open window. It used to start a second copy,
  and the two kept stopping each other.

## 0.7.1

- Mac: the media keys, Control Center and AirPods play, pause and skip. Music pauses when you take an AirPod
  out or your headphones disconnect.
- Mac: local files play through AirPods.

## 0.7.0

- Mac version, for Apple silicon and macOS 13 or newer. It isn't notarized, so the first time you have to
  allow it in System Settings > Privacy & Security.
- On the Mac, shortcuts use ⌘. Back and forward are ⌘[ and ⌘], full screen is ⇧⌘F.
- Tooltips show the shortcuts you've set. They always showed the defaults.

## 0.6.0

- Resona is called Feather now and has a new logo. Your settings, sign-in and history carry over.
- New layout. The player is at the bottom and up next has the right side.
- The window takes its colours from the cover. If you'd rather keep one theme, pick or make one in
  Settings > Customization.
- Frosted glass panels, also in Settings > Customization.
- The queue in full screen, next to the cover.
- You can like songs right in the list.
- The progress bar moves smoothly. It went in small steps and jumped when Spotify's player corrected the time.
- When one of Spotify's request limits is used up, only the things that need it wait. Everything used to stop.
- The first start after this update shows what's new. It's also in Settings > About.
- Linux: the command is `feather-player`, since `feather` is already Feather Wallet. If you added Resona to
  your app menu by hand, copy the new files over (the README has the commands). On Arch, `pacman -Syu`
  replaces `resona-bin`, and you don't have to touch `pacman.conf`.

## 0.5.6

- Linux: media keys, `playerctl` and the player widgets in bars work.
- In narrow windows there was only the sidebar and the player, with no page in between. The sidebar folds up
  now, and in the narrowest ones the player moves to the bottom.
- Linux: "Restart now" after an update started the old version again.
- Linux: only one Feather runs at a time. Two of them kept stopping each other's player.
- Linux: other accounts on the same computer could read the file with your Spotify sign-in.
- Arch: the package lists everything Spotify's player needs. Building it doesn't install an empty debug
  package anymore.

## 0.5.5

- Fixed blurry covers in Now Playing and in full screen. Spotify's player lists every cover in a few sizes
  without saying which is which, and Feather took the smallest.

## 0.5.4

- Fixed music jumping back to Feather when you started it on another device.
- The sidebar shows which device is playing and has a button to move the music to this PC. Full screen has
  both too.

## 0.5.3

- New lyrics in full screen and on the Lyrics page. They fill in as they're sung, a second singer is on the
  other side and backing vocals are under their line. Click a line to jump to it.
- Lyrics come from LRCLIB and Unison, whichever has more detail.
- The controls in full screen hide a second after the mouse stops.
- Volume in full screen, next to repeat.
- Artist banners, monthly listeners and followers.
- Spotify's own shelves on Home: Daily Mix, Discover Weekly, Release Radar and so on. They need a second
  sign-in, on Home or in Settings > Account, that Spotify doesn't support for other apps. It could stop
  working, and Spotify could act against your account. Everything else works without it.
- Drag songs in your playlists to reorder them, or right-click to move or remove them.
- "Add to playlist" and "Copy link" when you right-click a song.
- Windows: bold Arabic, Chinese, Japanese and Korean.

## 0.5.2

- Play buttons on cards flickered on some touchpads (seen on Hyprland), and clicking one opened the playlist
  instead of playing it.
- Settings crashed in narrow windows.
- Playlists opened from Home were a second copy of the one in your library.

## 0.5.1

- Updates only install when you click. If yours used to install on their own, you can turn that back on in
  Settings > Updates.
- Linux: no install script anymore. Run `./feather-player` from anywhere, or copy three files to have it in
  your app menu (see the README).
- Arch: a signed pacman repository, and a PKGBUILD to build it yourself.

## 0.5.0

- Linux version, for 64-bit with X11 or Wayland. Unzip it and run `./install.sh`.

## 0.4.2

- Uses about 115 MB of memory, down from 220. Most of it was fonts, graphics drivers it didn't use and covers
  that had scrolled away.
- Gives nearly all of its memory back to Windows a few seconds after you minimize it.

## 0.4.1

- Queue page, from Up next or with Ctrl+Shift+J. Drag songs to reorder them, play, skip or remove them, or
  move songs from the list into your queue.
- Recently played (Ctrl+H) has the songs you've played by day, with a filter. A song counts after 30 seconds.
  It starts with your last 50 plays on Spotify and is only saved on your PC.

## 0.4.0

- Windows installer instead of the PowerShell script. It doesn't need admin rights. There's still a zip.
- New artist pages, with every song an artist is on in one list you can filter and sort.
- New album pages, with the release date, the label and more by the same artist.
- Simpler home page, without the rotating banner. Songs you have on repeat get a shelf.
- Fixed a split second of the wrong song between two songs.
- The settings button and account menu line up with the player below them.

## 0.3.0

- Fixed playback stopping after a single song. Spotify's autoplay is off or never starts for some accounts,
  so Feather picks similar songs itself when it has to. You can turn that off in Settings > Playback.
- New settings with tabs.
- You can change the keyboard shortcuts. There are new ones for skipping 10 seconds, volume, mute, shuffle,
  repeat, like, up next, lyrics, full screen and settings.
- Holding Space kept toggling play and pause.
- Settings > About links to the source code and to reporting a problem, and opens the log folder.

## 0.2.0

- Feather updates itself from GitHub Releases. It can install on its own, ask first, or only check when you
  tell it to (Settings > Updates). 0.1.0 can't do that yet, so you have to download this one yourself.
- Fixed the text, buttons and cover on the home banner overlapping in narrow windows.
- Fixed the album name running into the progress bar in short windows.

## 0.1.0

First release.

- Library, home, search, playlists, albums and artists
- Plays through Spotify Soloist, which it downloads and keeps up to date
- Lyrics from LRCLIB, also in full screen and right to left
- Local MP3, FLAC, M4A, AAC, OGG and WAV files in the same queue
- Sidebar you can filter, sort, pin to and collapse
- Queue, shuffle and repeat
