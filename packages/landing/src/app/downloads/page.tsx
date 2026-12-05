import type { Metadata } from 'next';
import type { FC } from 'react';
import type { IconType } from 'react-icons';
import {
  PiAppleLogo,
  PiLinuxLogo,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';

import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';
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

const toCell = (item: DownloadItem): DownloadCell => ({
  name: item.platform,
  icon: ICONS[item.platform] ?? PiTerminal,
  desc: item.description,
  assets: item.links,
});

const DownloadsPage: FC = () => {
  const cliCells = cliDownloads.map(toCell);

  return (
    <DownloadsTemplate
      main={false}
      title="Downloads"
      tagline="CLI binaries are attached to the latest GitHub release."
      sections={[
        {
          icon: PiTerminal,
          title: 'free-tokens CLI',
          cells: cliCells,
          dropdown: true,
          note: (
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
          ),
        },
      ]}
    />
  );
};

export default DownloadsPage;
