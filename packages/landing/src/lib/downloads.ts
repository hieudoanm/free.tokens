import { repositoryUrl } from './site';

export const releaseDownloadUrl = (asset: string): string =>
  `${repositoryUrl}/releases/latest/download/${asset}`;

export const releasePageUrl = `${repositoryUrl}/releases/latest`;

export interface DownloadLink {
  label: string;
  href: string;
}

export interface DownloadItem {
  platform: string;
  description: string;
  links: DownloadLink[];
}

export const cliDownloads: DownloadItem[] = [
  {
    platform: 'macOS (Silicon)',
    description: 'Apple Silicon Macs — M1 and later.',
    links: [
      {
        label: 'Apple Silicon',
        href: releaseDownloadUrl('cli-free-tokens-aarch64-apple-darwin'),
      },
    ],
  },
  {
    platform: 'macOS (Intel)',
    description: 'Intel-based Macs.',
    links: [
      {
        label: 'Intel',
        href: releaseDownloadUrl('cli-free-tokens-x86_64-apple-darwin'),
      },
    ],
  },
  {
    platform: 'Linux',
    description: 'x86_64 GNU/Linux distributions.',
    links: [
      {
        label: 'x86_64',
        href: releaseDownloadUrl('cli-free-tokens-x86_64-unknown-linux-gnu'),
      },
    ],
  },
  {
    platform: 'Windows',
    description: 'Windows 10/11, x86_64.',
    links: [
      {
        label: '.exe',
        href: releaseDownloadUrl('cli-free-tokens-x86_64-pc-windows-msvc.exe'),
      },
    ],
  },
];
