# Feather's website

The site at [feather.nxsi.dev](https://feather.nxsi.dev), built with [Nuxt](https://nuxt.com) as
static pages. It reads the changelog from `../CHANGELOG.md` and the latest release from GitHub
while it builds.

```sh
npm install
npm run dev        # http://localhost:3000
npm run generate   # static site in .output/public
```

The page is grey, and takes the colours of the cover picked under the first picture, with the app's
own formula: see `app/composables/useTint.ts` and `app/assets/theme.css`.

The pictures in `public/shots` are the app itself, signed in to a real Spotify account. Album
covers and artist photos belong to their owners.

The lyrics section is live: `app/components/MiniPlayer.vue` moves and looks like the app's
full-screen player (`src/ui/lyrics` and `src/ui/stage`). The words aren't kept here. They come from
[LRCLIB](https://lrclib.net) when someone gets to them, as they do in the app.

The site's and the repository's addresses are in `shared/utils/links.ts`. `public/_redirects`, which
sends pacman to the packages, has them too.
