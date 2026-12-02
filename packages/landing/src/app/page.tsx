import type { Metadata } from 'next';
import type { FC } from 'react';
import {
  PiArrowCounterClockwise,
  PiBracketsCurly,
  PiKey,
  PiLightning,
  PiTerminal,
} from 'react-icons/pi';

import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import Terminal from '@/components/molecules/Terminal';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const FEATURES: Feature[] = [
  {
    title: 'One endpoint, every free provider',
    body: 'Google AI Studio, Groq, Cerebras, NVIDIA, Mistral, OpenRouter, Hugging Face and more — all behind a single OpenAI-compatible /v1/chat/completions endpoint on localhost.',
    icon: PiBracketsCurly,
  },
  {
    title: 'Automatic failover',
    body: 'When a provider rate-limits or a key dies, the router benches that credential and retries the next candidate — your client never sees the failure.',
    icon: PiArrowCounterClockwise,
  },
  {
    title: 'Keys stay local',
    body: 'Provider keys live in ~/.local/share/free-tokens/keys.json with 0600 permissions. Nothing leaves your machine except the upstream API calls themselves.',
    icon: PiKey,
  },
  {
    title: 'opencode built in',
    body: 'free-tokens setup writes the provider entry and auth credential for opencode, then sets your default model — one command and you are chatting on free tokens.',
    icon: PiTerminal,
  },
  {
    title: 'Zero config for agents',
    body: 'Any tool that speaks the OpenAI API works out of the box — point baseURL at http://127.0.0.1:8787/v1 and use any catalog model id.',
    icon: PiLightning,
  },
];

const DEMO_LINES = [
  '$ free-tokens keys add google',
  '→ key stored for google (AIza…)',
  '$ free-tokens serve',
  '→ listening on http://127.0.0.1:8787/v1',
  '→ 14 providers · 880 models cataloged',
  '$ free-tokens setup',
  '→ opencode configured: freetokens/gemini-2.5-flash',
  '$ curl localhost:8787/v1/chat/completions \\',
  '    -d \'{"model":"gemini-2.5-flash","messages":[…]}\'',
  '→ {"choices":[{"message":{"content":"PONG"}}]}',
];

const GITHUB = 'https://github.com/hieudoanm/free.tokens';

const HomePage: FC = () => {
  return (
    <>
      <Hero
        title={
          <>
            Free LLM <span className="text-primary">tokens</span>, proxied
            locally
          </>
        }
        description="free.tokens is a local OpenAI-compatible proxy that aggregates the free tiers of a dozen LLM providers behind one endpoint — with automatic failover, a cached model catalog, and one-command opencode setup."
        primary={{ label: 'Get the CLI', href: '/downloads/' }}
        secondary={{
          label: 'View on GitHub',
          href: GITHUB,
          external: true,
        }}
        stats={[
          { value: '14', label: 'providers' },
          { value: '880+', label: 'models' },
          { value: '0', label: 'API bills' },
        ]}>
        <Terminal lines={DEMO_LINES} />
      </Hero>
      <Features
        title="What’s inside"
        description="One localhost endpoint. Every free tier you can reach."
        features={FEATURES}
      />
      <CTA
        title="Ready to stop paying for tokens?"
        description="Free and open source — install the CLI and point opencode at localhost in under a minute."
        primary={{ label: 'Downloads', href: '/downloads/' }}
        secondary={{
          label: 'GitHub repository',
          href: GITHUB,
          external: true,
        }}
      />
    </>
  );
};

export default HomePage;
