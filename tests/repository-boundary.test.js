import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';

test('desktop source and CI do not contain Cloudflare server deployment or publishing capabilities', () => {
  const root = new URL('../', import.meta.url);
  const manifest = JSON.parse(readFileSync(new URL('package.json', root), 'utf8'));
  for (const dependency of ['wrangler', '@cloudflare/workers-types', 'miniflare']) {
    assert.ok(!manifest.dependencies?.[dependency]); assert.ok(!manifest.devDependencies?.[dependency]);
  }
  assert.ok(!existsSync(new URL('worker/wrangler.jsonc', root)));
  assert.ok(!existsSync(new URL('scripts/publish-release.mjs', root)));
  const workflow = readFileSync(new URL('.github/workflows/release.yml', root), 'utf8');
  assert.doesNotMatch(workflow, /CLOUDFLARE_API_TOKEN|SPARKLE_SIGNING_KEY|wrangler|publish-release/);
  const client = JSON.parse(readFileSync(new URL('src/update-service.json', root), 'utf8'));
  assert.deepEqual(Object.keys(client).sort(), ['origin', 'publicKey']);
  assert.equal(new URL(client.origin).protocol, 'https:');
  assert.equal(Buffer.from(client.publicKey, 'base64').length, 32);
});
