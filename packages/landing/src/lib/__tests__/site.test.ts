import { describe, expect, it } from 'vitest';
import { cliDownloads, releaseDownloadUrl, releasePageUrl } from '../downloads';
import { repositoryUrl, siteName, siteTagline, siteUrl } from '../site';

describe('site constants', () => {
  it('exposes the repository URL', () => {
    expect(repositoryUrl).toBe('https://github.com/hieudoanm/free.tokens');
  });

  it('defaults the site URL to GitHub Pages', () => {
    expect(siteUrl).toBe('https://hieudoanm.github.io/free.tokens');
  });

  it('exposes name and tagline', () => {
    expect(siteName).toBe('free.tokens');
    expect(siteTagline).toContain('proxy');
  });
});

describe('downloads', () => {
  it('builds release download URLs', () => {
    expect(releaseDownloadUrl('cli-free-tokens-x86_64-apple-darwin')).toBe(
      'https://github.com/hieudoanm/free.tokens/releases/latest/download/cli-free-tokens-x86_64-apple-darwin'
    );
  });

  it('exposes the release page URL', () => {
    expect(releasePageUrl).toBe(
      'https://github.com/hieudoanm/free.tokens/releases/latest'
    );
  });

  it('lists CLI downloads for all desktop platforms', () => {
    expect(cliDownloads.map((d) => d.platform)).toEqual([
      'macOS (Silicon)',
      'macOS (Intel)',
      'Linux',
      'Windows',
    ]);
    for (const item of cliDownloads) {
      for (const link of item.links) {
        expect(link.href).toContain('/releases/latest/download/');
        expect(link.href).toContain('cli-free-tokens-');
      }
    }
  });
});
