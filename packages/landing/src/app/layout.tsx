import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import { siteName, siteTagline, siteUrl } from '@/lib/site';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('freetokens-theme');if(!t){t=window.matchMedia('(prefers-color-scheme: dark)').matches?'freetokens-dark':'freetokens';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm/free.tokens';
const BASE = process.env.NODE_ENV === 'production' ? '/free.tokens' : '';
const LOGO =
  process.env.NODE_ENV === 'production' ? '/free.tokens/logo.svg' : '/logo.svg';
const NAV_LINKS = [{ label: 'Downloads', href: '/downloads/' }];

export const metadata: Metadata = {
  metadataBase: new URL(process.env.NEXT_PUBLIC_SITE_URL ?? siteUrl),
  title: {
    default: `${siteName} — ${siteTagline}`,
    template: `%s | ${siteName}`,
  },
  description:
    'free.tokens is a local OpenAI-compatible proxy that aggregates free-tier LLM providers — Google AI Studio, Groq, Cerebras, OpenRouter and more — behind one endpoint, with automatic failover and built-in opencode setup.',
  manifest: `${BASE}/manifest.json`,
  icons: {
    icon: [
      { url: `${BASE}/favicon.ico`, sizes: '16x16 32x32 48x48 256x256' },
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
      { url: `${BASE}/logo.svg`, type: 'image/svg+xml' },
    ],
    apple: [{ url: `${BASE}/logo.png`, sizes: '420x420' }],
  },
  keywords: [
    'free LLM API',
    'OpenAI-compatible proxy',
    'local LLM gateway',
    'free tokens',
    'opencode',
    'LLM provider aggregation',
    'Gemini',
    'Groq',
    'Cerebras',
  ],
  authors: [{ name: 'hieudoan', url: 'https://github.com/hieudoanm' }],
  category: 'developer tools',
  alternates: {
    languages: {
      en: siteUrl,
      'x-default': siteUrl,
    },
  },
  robots: {
    index: true,
    follow: true,
    googleBot: {
      index: true,
      follow: true,
      'max-video-preview': -1,
      'max-image-preview': 'large',
      'max-snippet': -1,
    },
  },
  openGraph: {
    title: `${siteName} — ${siteTagline}`,
    description:
      'A local OpenAI-compatible proxy that aggregates free-tier LLM providers behind one endpoint, with automatic failover and built-in opencode setup.',
    url: siteUrl,
    type: 'website',
    siteName,
    images: [`${BASE}/og.png`],
  },
  twitter: {
    card: 'summary',
    title: `${siteName} — ${siteTagline}`,
    description:
      'A local OpenAI-compatible proxy that aggregates free-tier LLM providers behind one endpoint, with automatic failover and built-in opencode setup.',
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: siteName,
      url: siteUrl,
      description: siteTagline,
    },
    {
      '@type': 'SoftwareApplication',
      name: 'free.tokens',
      applicationCategory: 'DeveloperApplication',
      description:
        'Local OpenAI-compatible proxy aggregating free-tier LLM providers with automatic failover and opencode integration.',
      url: siteUrl,
      codeRepository: GITHUB,
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

const RootLayout: FC<{ children: ReactNode }> = ({ children }) => {
  return (
    <html
      lang="en"
      data-theme="freetokens"
      suppressHydrationWarning
      className={`h-full scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
      <body className="flex min-h-full flex-col">
        <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
        />
        <Navbar
          name="free.tokens"
          logoSrc={LOGO}
          links={NAV_LINKS}
          githubUrl={GITHUB}
        />
        <main className="flex-1">{children}</main>
        <Footer
          name="free.tokens"
          tagline="Free LLM tokens, proxied locally · MIT"
          githubUrl={GITHUB}
        />
      </body>
    </html>
  );
};

export default RootLayout;
