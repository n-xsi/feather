import { SITE_URL } from './shared/utils/links'

const description = 'A Spotify client written in Rust instead of a web page in Chromium. Needs Spotify Premium. Open source.'

export default defineNuxtConfig({
  compatibilityDate: '2026-12-01',
  devtools: { enabled: false },
  css: ['@fontsource-variable/figtree/wght.css', '~/assets/theme.css', '~/assets/main.css'],
  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      title: 'Feather, a light Spotify client for Windows, Mac and Linux',
      meta: [
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        { name: 'color-scheme', content: 'dark' },
        { name: 'theme-color', content: '#1a1a1c' },
        { name: 'description', content: description },
        // without og:description, Discord shows only this and the picture
        { property: 'og:title', content: 'feather' },
        { property: 'og:image', content: `${SITE_URL}/og.png` },
        { property: 'og:image:width', content: '1200' },
        { property: 'og:image:height', content: '630' },
        { property: 'og:image:alt', content: 'Feather’s home page' },
        { name: 'twitter:card', content: 'summary_large_image' },
      ],
      link: [{ rel: 'icon', type: 'image/png', href: '/favicon.png' }],
    },
  },
  nitro: {
    // on Cloudflare it would pick the Workers preset by itself
    preset: 'static',
    prerender: { routes: ['/', '/setup', '/changelog', '/arch'], crawlLinks: true, ignore: ['/arch/x86_64'] },
  },
})
