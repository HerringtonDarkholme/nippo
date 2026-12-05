// Renders the Remotion copy once with the given x264 settings and prints
// its progress as JSON lines on stdout, for bench/race.py:
//   {"elapsed_ms": 1234, "completed_frames": 120, "phase": "Rendering"}
// The clock starts when this script starts; the bundle in out/bundle must
// already exist (render.sh builds it). The last line is the finished file.
//
//   node race.mjs OUT.mp4 [concurrency] [x264 preset] [crf]
import {renderMedia, selectComposition} from '@remotion/renderer';

const started = performance.now();
const [out = 'out/race.mp4', concurrency, preset = 'veryfast', crf = '18'] = process.argv.slice(2);
const say = (completed, phase) =>
	console.log(JSON.stringify({elapsed_ms: Math.round(performance.now() - started), completed_frames: completed, phase}));

say(0, 'Preparing');
const serveUrl = new URL('./out/bundle', import.meta.url).pathname;
const composition = await selectComposition({serveUrl, id: 'Showcase'});
let last = -1;
let lastPhase = '';
await renderMedia({
	composition,
	serveUrl,
	codec: 'h264',
	outputLocation: out,
	x264Preset: preset,
	crf: Number(crf),
	chromiumOptions: {gl: 'angle'},
	...(concurrency ? {concurrency: Number(concurrency)} : {}),
	onProgress: ({renderedFrames, stitchStage}) => {
		const phase = renderedFrames >= composition.durationInFrames || stitchStage === 'muxing' ? 'Encoding' : 'Rendering';
		if (renderedFrames !== last || phase !== lastPhase) {
			last = renderedFrames;
			lastPhase = phase;
			say(renderedFrames, phase);
		}
	},
});
say(composition.durationInFrames, 'Complete');
