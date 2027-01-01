import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const json = path => JSON.parse(readFileSync(path, 'utf8'));
const lightning = /(?:^|[/\\])lightningcss(?:$|[-./\\])/i;

// Lockfile metadata alone cannot tell us what Vite actually shipped.
for (const [path, pkg] of Object.entries(json('package-lock.json').packages)) {
  if (lightning.test(path)) assert.equal(pkg.dev, true, path + ' must be dev-only');
}
const bundled = json('dist/third-party-licenses.json');
assert(bundled.some(pkg => pkg.name === 'react'), 'Missing Vite bundle inventory');
for (const pkg of bundled) {
  assert(!lightning.test(pkg.name) && !pkg.identifier?.includes('MPL-2.0'),
    pkg.name + ' must not be bundled');
}

for (const file of readdirSync('dist', { recursive: true })) {
  assert(!lightning.test(file) && !file.endsWith('.node'),
    'Unexpected build dependency in dist: ' + file);
}
const tauri = json('src-tauri/tauri.conf.json');
assert.equal(tauri.build.frontendDist, '../dist');
for (const path of Object.keys(tauri.bundle.resources)) {
  assert(!path.includes('node_modules') && !lightning.test(path), 'Unexpected Tauri resource: ' + path);
}
console.log('Checked ' + bundled.length + ' bundled npm packages and desktop resource paths.');
