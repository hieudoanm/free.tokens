import type { Metadata } from 'next';
import type { FC } from 'react';
import type { IconType } from 'react-icons';
import {
  PiAppleLogo,
  PiDownloadSimple,
  PiLinuxLogo,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';

import SectionHead from '@/components/molecules/SectionHead';
import {
  cliDownloads,
  releasePageUrl,
  type DownloadItem,
} from '@/lib/downloads';
import { repositoryUrl } from '@/lib/site';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download the free.tokens CLI — a local OpenAI-compatible proxy for free-tier LLM providers.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = repositoryUrl;
const RELEASE_PAGE = releasePageUrl;

const ICONS: Record<string, IconType> = {
  'macOS (Silicon)': PiAppleLogo,
  'macOS (Intel)': PiAppleLogo,
  Linux: PiLinuxLogo,
  Windows: PiWindowsLogo,
};

interface Cell {
  name: string;
  icon: IconType;
  desc: string;
  assets: { label: string; href: string }[];
}

const toCell = (item: DownloadItem): Cell => ({
  name: item.platform,
  icon: ICONS[item.platform] ?? PiTerminal,
  desc: item.description,
  assets: item.links,
});

const DownloadCard: FC<{ cell: Cell }> = ({ cell }) => (
  <article className="card border-base-300 bg-base-100 border p-6">
    <div className="bg-accent/10 text-accent mb-3.5 flex h-11 w-11 items-center justify-center rounded-lg">
      <cell.icon className="h-6 w-6" />
    </div>
    <h3 className="text-base-content m-0 mb-2 text-lg leading-tight text-balance">
      {cell.name}
    </h3>
    <p className="text-base-content/60 mb-5 text-sm">{cell.desc}</p>
    <div className="flex flex-wrap gap-2">
      {cell.assets.map((asset) => (
        <a
          key={asset.href}
          href={asset.href}
          className="btn btn-primary btn-sm gap-1.5">
          <PiDownloadSimple aria-hidden="true" className="h-4 w-4" />
          {asset.label}
        </a>
      ))}
    </div>
  </article>
);

const DownloadsPage: FC = () => {
  const cliCells = cliDownloads.map(toCell);

  return (
    <section className="py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="Downloads"
          description="CLI binaries are attached to the latest GitHub release."
        />

        <div className="mb-12">
          <div className="mb-5 flex items-center gap-3">
            <PiTerminal className="text-primary h-6 w-6" />
            <h2 className="text-base-content m-0 text-xl font-bold">
              free-tokens CLI
            </h2>
          </div>
          <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-4">
            {cliCells.map((cell) => (
              <DownloadCard key={cell.name} cell={cell} />
            ))}
          </div>
          <div className="bg-base-200 mt-6 rounded-2xl p-6">
            <h3 className="text-base-content m-0 mb-2 flex items-center gap-2 text-lg">
              <PiTerminal className="h-5 w-5" />
              Build from source
            </h3>
            <p className="text-base-content/60 mb-4 text-sm">
              Prefer to build it yourself? Clone the repository and run:
            </p>
            <code className="bg-neutral text-neutral-content block overflow-x-auto rounded-lg px-4 py-3 font-mono text-sm">
              git clone {GITHUB} && cd free.tokens && cargo build --release -p
              free-tokens-cli
            </code>
            <p className="text-base-content/50 mt-4 text-sm">
              The binary lands at{' '}
              <code className="font-mono">target/release/free-tokens</code>.
              Releases:{' '}
              <a
                href={RELEASE_PAGE}
                target="_blank"
                rel="noopener noreferrer"
                className="link link-primary">
                github.com/hieudoanm/free.tokens/releases ↗
              </a>
            </p>
          </div>
        </div>
      </div>
    </section>
  );
};

export default DownloadsPage;
