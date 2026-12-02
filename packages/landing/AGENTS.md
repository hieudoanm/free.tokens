# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export landing page + Tailwind CSS v4 + DaisyUI
5, deployed to GitHub Pages at `https://hieudoanm.github.io/free.tokens/`
(project site — `basePath: "/free.tokens"`, `assetPrefix` likewise in
production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run typecheck
pnpm run test     # vitest
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, and the global `Navbar`/`Footer` (all
  content passed as props).
- `src/app/page.tsx` — home page content passed to the shared components.
- `src/app/downloads/page.tsx` — CLI download cards driven by
  `src/lib/downloads.ts`.
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`, `ThemeToggle`). These files are
  **byte-identical across all `hieudoanm/*/packages/landing` repos** (only the
  theme names in `ThemeToggle` differ per repo) — do not fork them; pass content
  via props instead.
- `src/app/globals.css` — Tailwind v4 imports + the custom DaisyUI `freetokens`
  light/dark themes.
- `src/lib/site.ts` — repository URL, site URL (`NEXT_PUBLIC_SITE_URL`), name,
  tagline.
- `src/lib/downloads.ts` — maps release artifact names to GitHub Releases URLs.
  Asset names follow the `cli-free-tokens-<target>` convention and must stay in
  sync with the release workflow when binaries ship.
- `public/` — `favicon.ico`, `favicon.svg`, `logo.*`, `og.png`/`og.svg`,
  `robots.txt`, `llms.txt`, `humans.txt`, `manifest.json`, served under
  `/free.tokens/` in production.
- `src/app/sitemap.ts` — generates `/sitemap.xml` at build time; do not also
  keep a static `public/sitemap.xml` (they would collide).

## Conventions

- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features or API routes.
- `basePath`/`assetPrefix` are `/free.tokens` in production builds; `next/link`
  and metadata get it automatically, raw `<img src>` paths must include it (see
  the `LOGO` constant in `layout.tsx`).
- Theme is light/dark via `data-theme="freetokens"`/`"freetokens-dark"` on
  `<html>`; the init script in `layout.tsx` must stay in sync with
  `ThemeToggle`'s storage key (`freetokens-theme`) and theme names.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- Raster assets (`logo.png`, `og.png`, `favicon.ico`) are rendered from the SVG
  sources with `rsvg-convert` + ImageMagick — regenerate them when the SVGs
  change.
- Do not commit `.next/`, `out/`, coverage output, or `*.tsbuildinfo`.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run test` + `pnpm run build`
(static export must produce `out/`).
