import React, {useEffect, useState} from 'react';
import {continueRender, delayRender, staticFile} from 'remotion';
import {getAudioData, type AudioData} from '@remotion/media-utils';
import {TTFLoader} from 'three/examples/jsm/loaders/TTFLoader.js';
import {Font} from 'three/examples/jsm/loaders/FontLoader.js';
import 'katex/dist/katex.min.css';
import {rng} from './common';

/**
 * Everything computed once per browser tab before the first frame, like
 * nippo's prepare!(): fonts, the particle targets sampled from text pixels,
 * the score's samples for the level meter, and the extrusion font.
 */
export type Prepared = {
	particles: {tx: Float32Array; ty: Float32Array; sx: Float32Array; sy: Float32Array; delay: Float32Array};
	audio: AudioData;
	titleFont: Font;
};

let prepared: Prepared | null = null;
export const usePrepared = (): Prepared => {
	if (!prepared) throw new Error('not prepared');
	return prepared;
};

const loadFonts = async () => {
	const faces = [
		new FontFace('Inter', `url(${staticFile('InterVariable.ttf')}) format('truetype')`, {weight: '100 900'}),
		new FontFace('JetBrains Mono', `url(${staticFile('JetBrainsMono.ttf')}) format('truetype')`, {weight: '100 900'}),
	];
	await Promise.all(faces.map((f) => f.load()));
	faces.forEach((f) => (document.fonts as unknown as Set<FontFace>).add(f));
	await Promise.all([
		document.fonts.load('900 330px Inter'),
		document.fonts.load('27px "JetBrains Mono"'),
		document.fonts.load('72px KaTeX_Main'),
		document.fonts.load('italic 72px KaTeX_Math'),
	]);
};

const COUNT = 3200;
const SPREAD = 700;

const sampleParticles = (): Prepared['particles'] => {
	const c = document.createElement('canvas');
	c.width = 1920;
	c.height = 1080;
	const ctx = c.getContext('2d', {willReadFrequently: true})!;
	ctx.font = '900 330px Inter';
	ctx.fillStyle = '#fff';
	ctx.textBaseline = 'alphabetic';
	// text box top at y = 300, Inter's ascender is 0.96875 em
	ctx.fillText('nippo', 530, 300 + 0.96875 * 330);
	const data = ctx.getImageData(0, 0, 1920, 1080).data;
	const ink: number[] = [];
	for (let y = 0; y < 1080; y++) {
		for (let x = 0; x < 1920; x++) {
			if (data[(y * 1920 + x) * 4 + 3] > 128) ink.push(y * 1920 + x);
		}
	}
	const r = rng(17);
	const tx = new Float32Array(COUNT);
	const ty = new Float32Array(COUNT);
	const sx = new Float32Array(COUNT);
	const sy = new Float32Array(COUNT);
	const delay = new Float32Array(COUNT);
	for (let i = 0; i < COUNT; i++) {
		const p = ink[Math.floor(r() * ink.length)];
		tx[i] = (p % 1920) + r() - 0.5;
		ty[i] = Math.floor(p / 1920) + r() - 0.5;
		const a = r() * Math.PI * 2;
		const d = SPREAD * Math.sqrt(r());
		sx[i] = tx[i] + Math.cos(a) * d * 1.25;
		sy[i] = ty[i] + Math.sin(a) * d * 0.8;
		delay[i] = r() * 0.15;
	}
	return {tx, ty, sx, sy, delay};
};

const prepare = async (): Promise<Prepared> => {
	const fontsP = loadFonts();
	const audioP = getAudioData(staticFile('showcase-score.wav'));
	const ttfP = new TTFLoader().loadAsync(staticFile('Inter-Black.ttf'));
	await fontsP;
	const particles = sampleParticles();
	const [audio, ttf] = await Promise.all([audioP, ttfP]);
	return {particles, audio, titleFont: new Font(ttf as any)};
};

/** Renders nothing until preparation is done; holds the frame meanwhile. */
export const PrepareGate: React.FC<{children: React.ReactNode}> = ({children}) => {
	const [ready, setReady] = useState(prepared !== null);
	const [handle] = useState(() => (prepared ? null : delayRender('prepare')));
	useEffect(() => {
		if (prepared) return;
		prepare()
			.then((p) => {
				prepared = p;
				setReady(true);
			})
			.catch((e) => {
				console.error(e);
				throw e;
			});
	}, [handle]);
	useEffect(() => {
		// Release only after the children have committed their first frame.
		if (ready && handle !== null) continueRender(handle);
	}, [ready, handle]);
	return ready ? <>{children}</> : null;
};

/** RMS level of the score around a global time, 0..1. */
export const levelAt = (audio: AudioData, globalT: number) => {
	const ch = audio.channelWaveforms[0];
	const rate = audio.sampleRate;
	const center = Math.floor(globalT * rate);
	const win = 2048;
	let sum = 0;
	let n = 0;
	for (let i = Math.max(0, center - win); i < Math.min(ch.length, center + win); i++) {
		sum += ch[i] * ch[i];
		n++;
	}
	const rms = n ? Math.sqrt(sum / n) : 0;
	return Math.min(1, rms * 1.6);
};
