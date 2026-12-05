// Renders a list of frames as PNG stills with one shared browser.
// usage: node stills.mjs <outDir> <frame> [frame...]   (GL from $GL, default angle)
import {openBrowser, renderStill, selectComposition} from '@remotion/renderer';
import path from 'node:path';

const [outDir, ...frames] = process.argv.slice(2);
const serveUrl = path.resolve(process.env.BUNDLE ?? 'out/bundle');
const gl = process.env.GL ?? 'angle';
const browser = await openBrowser('chrome', {chromiumOptions: {gl}});
const composition = await selectComposition({serveUrl, id: 'Showcase', puppeteerInstance: browser, chromiumOptions: {gl}});
for (const f of frames) {
	const t0 = Date.now();
	await renderStill({serveUrl, composition, frame: Number(f), output: path.join(outDir, `f${f}.png`), puppeteerInstance: browser, chromiumOptions: {gl}, overwrite: true});
	console.log(`frame ${f}: ${Date.now() - t0} ms`);
}
await browser.close({silent: true});
