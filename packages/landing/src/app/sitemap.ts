import type { MetadataRoute } from 'next';

import { siteUrl } from '@/lib/site';

export const dynamic = 'force-static';

const sitemap = (): MetadataRoute.Sitemap => [
  { url: `${siteUrl}/`, changeFrequency: 'weekly', priority: 1 },
  {
    url: `${siteUrl}/downloads/`,
    changeFrequency: 'monthly',
    priority: 0.8,
  },
];

export default sitemap;
