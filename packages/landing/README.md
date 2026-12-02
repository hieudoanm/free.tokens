# @freetokens/landing

Static landing site for [free.tokens](https://github.com/hieudoanm/free.tokens)
— a local OpenAI-compatible proxy for free-tier LLM providers.

Next.js 16 static export (`output: "export"` → `out/`), Tailwind v4 + DaisyUI,
deployed to GitHub Pages at `https://hieudoanm.github.io/free.tokens/`
(`basePath`/`assetPrefix` are `/free.tokens` in production builds).

## Commands

```bash
pnpm install
pnpm run dev    # http://localhost:3000
pnpm run build  # static export → out/
pnpm run lint
pnpm run typecheck
pnpm run test
```

Shared components under `src/components/molecules/` are byte-identical across
`hieudoanm/*/packages/landing` repos — pass content via props, do not fork them.
See `AGENTS.md` for conventions.
