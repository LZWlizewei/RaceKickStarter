import { defineConfig } from 'astro/config';
import svelte from '@astrojs/svelte';
import tailwindcss from '@tailwindcss/vite';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const docsDir = path.resolve(__dirname, '../docs');
const SHARED_FOLDERS = ['images', 'reddit'];

const MIME_TYPES = {
  '.png': 'image/png',
  '.gif': 'image/gif',
  '.mp4': 'video/mp4',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
};

function createDocsMediaMiddleware() {
  return (req, res, next) => {
    const cleanUrl = decodeURIComponent((req.url || '').split('?')[0]);
    const stripped = cleanUrl.replace(/^\/RaceKickStarter/, '');
    const match = SHARED_FOLDERS.find((f) => stripped.startsWith(`/${f}/`));
    if (!match) return next();

    const filePath = path.join(docsDir, stripped.slice(1));
    if (!filePath.startsWith(docsDir) || !fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
      return next();
    }
    const ext = path.extname(filePath).toLowerCase();
    res.setHeader('Content-Type', MIME_TYPES[ext] || 'application/octet-stream');
    fs.createReadStream(filePath).pipe(res);
  };
}

function sharedDocsMediaIntegration() {
  return {
    name: 'shared-docs-media',
    hooks: {
      'astro:config:setup': ({ updateConfig }) => {
        updateConfig({
          vite: {
            plugins: [
              {
                name: 'shared-docs-media-dev',
                configureServer(server) {
                  server.middlewares.use(createDocsMediaMiddleware());
                },
                configurePreviewServer(server) {
                  server.middlewares.use(createDocsMediaMiddleware());
                },
              },
            ],
          },
        });
      },
      'astro:build:done': ({ dir }) => {
        const outDir = fileURLToPath(dir);
        for (const folder of SHARED_FOLDERS) {
          const src = path.join(docsDir, folder);
          const dest = path.join(outDir, folder);
          if (fs.existsSync(src)) {
            fs.cpSync(src, dest, { recursive: true, force: true });
          }
        }
      },
    },
  };
}

const base = process.env.ASTRO_BASE ?? (process.env.GITHUB_ACTIONS === 'true' ? '/RaceKickStarter' : '/');

export default defineConfig({
  site: 'https://lzwlizewei.github.io',
  base,
  integrations: [svelte(), sharedDocsMediaIntegration()],
  vite: {
    plugins: [tailwindcss()],
  },
});
