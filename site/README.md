# Resona's website

The site at [resona.nxsi.dev](https://resona.nxsi.dev), built with [Nuxt](https://nuxt.com) as
static pages. It reads the changelog from `../CHANGELOG.md` and the latest release from GitHub
while it builds.

```sh
npm install
npm run dev        # http://localhost:3000
npm run generate   # static site in .output/public
```

The page takes its colours from the picture in view, with the app's own formula: see
`app/composables/useTint.ts` and `app/assets/main.css`.

The pictures and the film in `public/shots` are the app itself, in its preview mode (see the main
README) with made-up songs and artists. The covers are public domain works from the
[Cleveland Museum of Art](https://www.clevelandart.org/open-access).
