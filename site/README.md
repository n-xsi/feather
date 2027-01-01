# feather.nxsi.dev

A static [Nuxt](https://nuxt.com) site. The build reads `../CHANGELOG.md` for the changelog page and
asks GitHub for the latest release.

```sh
npm install
npm run dev        # http://localhost:3000
npm run generate   # writes .output/public
```

The front page takes its colours from the song picked there. The songs are in
`app/composables/useSong.ts`, their colours in `app/assets/theme.css`.

`public/shots` has screenshots of the app signed in to a real account, most of them once per song
(`home-gold-1160.webp`). Covers and artist photos belong to their owners.

Addresses are in `shared/utils/links.ts`. `public/_redirects` sends pacman to the packages on GitHub
and has them too.
