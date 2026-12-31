import { SITE_URL } from './shared/utils/links'

// Feather's website: static pages, built with `npm run generate` into .output/public.
export default defineNuxtConfig({
  compatibilityDate: '2026-12-01',
  devtools: { enabled: false },
  css: ['@fontsource-variable/figtree/wght.css', '~/assets/theme.css', '~/assets/main.css'],
  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      title: 'Feather: a light Spotify client for Windows, Mac and Linux',
      meta: [
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        { name: 'color-scheme', content: 'dark' },
        { name: 'theme-color', content: '#1f1f1f' },
        {
          name: 'description',
          content:
            'Feather is a small, native Spotify client for Windows, Mac and Linux, with synced lyrics, local files, a real queue and listening history. Free and open source.',
        },
        { property: 'og:title', content: 'Feather' },
        { property: 'og:description', content: 'A small, native Spotify client for Windows, Mac and Linux.' },
        { property: 'og:image', content: `${SITE_URL}/og.png` },
        { property: 'og:image:width', content: '1200' },
        { property: 'og:image:height', content: '630' },
        { property: 'og:image:alt', content: 'Feather’s home page: the library, songs on repeat and the player along the bottom' },
        { property: 'og:url', content: `${SITE_URL}/` },
        { name: 'twitter:card', content: 'summary_large_image' },
      ],
      link: [{ rel: 'icon', type: 'image/png', href: '/favicon.png' }],
    },
  },
  nitro: {
    // Plain static files, wherever it's built (Cloudflare's builder would otherwise pick its own preset).
    preset: 'static',
    prerender: { routes: ['/', '/changelog', '/arch'], crawlLinks: true, ignore: ['/arch/x86_64'] },
  },
})
