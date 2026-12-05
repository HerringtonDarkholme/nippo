import React, {useLayoutEffect, useRef} from 'react';
import {AbsoluteFill, useCurrentFrame, useVideoConfig} from 'remotion';

export const W = 1920;
export const H = 1080;
export const FPS = 30;
export const INK = '#05060f';
export const BEAT = 0.5;
// Where each scene starts on the global clock, in seconds.
export const STARTS = [0, 6, 12, 18, 24, 28, 34];

export const SANS = 'Inter, sans-serif';
export const MONO = '"JetBrains Mono", monospace';

export const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
/** Cubic ease-out, as in the nippo source. */
export const ease = (u: number) => {
	const v = clamp01(u);
	return 1 - (1 - v) * (1 - v) * (1 - v);
};
export const easeInOut = (u: number) => {
	const v = clamp01(u);
	return v < 0.5 ? 4 * v * v * v : 1 - Math.pow(-2 * v + 2, 3) / 2;
};
export const easeOut = ease;
/** Linear progress between two times (seconds), optionally eased. */
export const progress = (t: number, a: number, b: number, fn: (u: number) => number = clamp01) =>
	fn((t - a) / (b - a));

export const useT = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	return frame / fps;
};

/** Deterministic PRNG (mulberry32). */
export const rng = (seed: number) => {
	let a = seed >>> 0;
	return () => {
		a = (a + 0x6d2b79f5) >>> 0;
		let t = a;
		t = Math.imul(t ^ (t >>> 15), t | 1);
		t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
};

// ------------------------------------------------------------ the score's beat
// The score puts a kick on every beat from bar 1 (2.0 s) to the end of bar 19
// (40.0 s), plus the final hit at 38.0 s. nippo analyzes the samples; here the
// grid is known, so the pulse is computed from it.
const KICKS: number[] = (() => {
	const k: number[] = [];
	for (let t = 2.0; t < 40.0 - 1e-6; t += BEAT) k.push(t);
	k.push(38.0);
	return k.sort((a, b) => a - b);
})();

export const pulseAt = (globalT: number, decay = 0.22) => {
	let best = Infinity;
	for (const k of KICKS) {
		if (k <= globalT + 1e-6) best = Math.min(best, globalT - k);
	}
	if (!Number.isFinite(best)) return 0;
	return Math.exp((-3 * best) / decay);
};

export const beatsAt = (globalT: number) => {
	let n = 0;
	for (const k of KICKS) if (k <= globalT + 1e-6) n++;
	return n;
};

// ------------------------------------------------------------ chapter label

export const Chapter: React.FC<{number: string; name: string}> = ({number, name}) => {
	const t = useT();
	const shown = ease(t / 0.6);
	return (
		<div
			style={{
				position: 'absolute',
				left: 0,
				top: 0,
				transform: `translate(${120 - 40 * (1 - shown)}px, 96px)`,
				opacity: shown,
				fontFamily: SANS,
				fontSize: 24,
				lineHeight: '29px',
			}}
		>
			<div style={{position: 'absolute', left: 0, top: 0, width: 6, height: 44, borderRadius: 3, background: '#f472b6'}} />
			<div style={{position: 'absolute', left: 22, top: 8, fontWeight: 800, color: '#f472b6', whiteSpace: 'nowrap'}}>{number}</div>
			<div style={{position: 'absolute', left: 70, top: 8, fontWeight: 600, color: 'rgba(255,255,255,0.85)', whiteSpace: 'nowrap'}}>{name}</div>
		</div>
	);
};

// ------------------------------------------------------------ film finish

/**
 * Film grain drawn per frame into a full-resolution canvas (2 M pixels of
 * seeded noise), plus a vignette. Applied over a scene's art, like nippo's
 * film_finish(.CleanCinematic, seed).
 */
export const FilmGrain: React.FC<{seed: number}> = ({seed}) => {
	const ref = useRef<HTMLCanvasElement>(null);
	const frame = useCurrentFrame();
	useLayoutEffect(() => {
		const canvas = ref.current;
		if (!canvas) return;
		const ctx = canvas.getContext('2d');
		if (!ctx) return;
		const img = ctx.createImageData(W, H);
		const px = new Uint32Array(img.data.buffer);
		// xorshift32, seeded by scene and frame
		let s = (Math.imul(seed + 1, 0x9e3779b1) ^ Math.imul(frame + 1, 0x85ebca6b)) >>> 0 || 1;
		for (let i = 0; i < px.length; i++) {
			s ^= s << 13;
			s >>>= 0;
			s ^= s >>> 17;
			s ^= s << 5;
			s >>>= 0;
			const v = s & 0xff;
			// gray value, alpha 20 (~8 %): ABGR in little-endian
			px[i] = (20 << 24) | (v << 16) | (v << 8) | v;
		}
		ctx.putImageData(img, 0, 0);
	}, [frame, seed]);
	return (
		<>
			<canvas
				ref={ref}
				width={W}
				height={H}
				style={{position: 'absolute', left: 0, top: 0, width: W, height: H, mixBlendMode: 'overlay'}}
			/>
			<AbsoluteFill
				style={{
					background: 'radial-gradient(ellipse 75% 75% at 50% 50%, rgba(0,0,0,0) 55%, rgba(0,0,0,0.42) 100%)',
				}}
			/>
		</>
	);
};

/** A scene's frame: its art under the film finish, the chapter on top. */
export const Finished: React.FC<{
	number: string;
	name: string;
	seed: number;
	children: React.ReactNode;
	style?: React.CSSProperties;
}> = ({number, name, seed, children, style}) => (
	<AbsoluteFill style={{overflow: 'hidden', background: INK, ...style}}>
		<AbsoluteFill>
			{children}
			<FilmGrain seed={seed} />
		</AbsoluteFill>
		<Chapter number={number} name={name} />
	</AbsoluteFill>
);

// ------------------------------------------------------------ backgrounds

type AuroraPalette = 'midnightCyan' | 'ember';

/**
 * Animated aurora: drifting radial blobs plus diagonal light rays, all CSS
 * gradients that Chrome re-rasterizes every frame because they move.
 */
export const Aurora: React.FC<{palette: AuroraPalette; seed: number; opacity?: number}> = ({
	palette,
	seed,
	opacity = 1,
}) => {
	const t = useT();
	const r = rng(seed);
	const ph = [r(), r(), r(), r(), r(), r()].map((v) => v * Math.PI * 2);
	const d = (i: number, amp: number, speed: number) => amp * Math.sin(t * speed + ph[i]);
	const blobs =
		palette === 'midnightCyan'
			? [
					`radial-gradient(ellipse 55% 60% at ${22 + d(0, 6, 0.35)}% ${18 + d(1, 5, 0.3)}%, rgba(76,29,149,0.95), rgba(76,29,149,0) 70%)`,
					`radial-gradient(ellipse 50% 65% at ${82 + d(2, 6, 0.28)}% ${42 + d(3, 7, 0.33)}%, rgba(14,116,144,0.9), rgba(14,116,144,0) 72%)`,
					`radial-gradient(ellipse 70% 50% at ${48 + d(4, 8, 0.22)}% ${88 + d(5, 5, 0.27)}%, rgba(30,58,138,0.75), rgba(30,58,138,0) 70%)`,
					`radial-gradient(ellipse 40% 40% at ${60 + d(1, 10, 0.4)}% ${30 + d(0, 8, 0.31)}%, rgba(8,145,178,0.45), rgba(8,145,178,0) 70%)`,
				]
			: [
					`radial-gradient(ellipse 60% 60% at ${55 + d(0, 6, 0.35)}% ${45 + d(1, 5, 0.3)}%, rgba(194,65,12,0.85), rgba(194,65,12,0) 70%)`,
					`radial-gradient(ellipse 50% 55% at ${18 + d(2, 6, 0.28)}% ${78 + d(3, 7, 0.33)}%, rgba(153,27,27,0.85), rgba(153,27,27,0) 72%)`,
					`radial-gradient(ellipse 60% 45% at ${80 + d(4, 8, 0.22)}% ${20 + d(5, 5, 0.27)}%, rgba(88,28,135,0.6), rgba(88,28,135,0) 70%)`,
					`radial-gradient(ellipse 35% 35% at ${40 + d(1, 10, 0.4)}% ${30 + d(0, 8, 0.31)}%, rgba(234,88,12,0.4), rgba(234,88,12,0) 70%)`,
				];
	const rayShift = 6 * Math.sin(t * 0.25 + ph[2]);
	const rays = `linear-gradient(115deg, rgba(255,255,255,0) ${18 + rayShift}%, rgba(186,230,253,0.07) ${24 + rayShift}%, rgba(255,255,255,0) ${31 + rayShift}%, rgba(255,255,255,0) ${44 + rayShift}%, rgba(186,230,253,0.05) ${50 + rayShift}%, rgba(255,255,255,0) ${58 + rayShift}%)`;
	return (
		<AbsoluteFill
			style={{
				opacity,
				backgroundImage: [rays, ...blobs].join(','),
				backgroundColor: palette === 'midnightCyan' ? '#060a1c' : '#140812',
			}}
		/>
	);
};

/** A line grid, optionally drifting. */
export const Grid: React.FC<{color: string; spacing: number; dx?: number; dy?: number}> = ({
	color,
	spacing,
	dx = 0,
	dy = 0,
}) => (
	<AbsoluteFill
		style={{
			backgroundImage: `linear-gradient(to right, ${color} 1px, transparent 1px), linear-gradient(to bottom, ${color} 1px, transparent 1px)`,
			backgroundSize: `${spacing}px ${spacing}px`,
			backgroundPosition: `${dx}px ${dy}px`,
		}}
	/>
);

// ------------------------------------------------------------ word reveal

/**
 * Words rising and fading in one after another: reveal_words(start, stagger,
 * duration, rise).
 */
export const RevealWords: React.FC<{
	text: string;
	start: number;
	stagger: number;
	duration: number;
	rise: number;
	style: React.CSSProperties;
	wordStyle?: (word: string, i: number) => React.CSSProperties | undefined;
}> = ({text, start, stagger, duration, rise, style, wordStyle}) => {
	const t = useT();
	const words = text.split(' ');
	return (
		<div style={{whiteSpace: 'nowrap', ...style}}>
			{words.map((w, i) => {
				const e = ease((t - start - i * stagger) / duration);
				return (
					<React.Fragment key={i}>
						<span
							style={{
								display: 'inline-block',
								opacity: e,
								transform: `translateY(${rise * (1 - e)}px)`,
								...wordStyle?.(w, i),
							}}
						>
							{w}
						</span>
						{i < words.length - 1 ? ' ' : null}
					</React.Fragment>
				);
			})}
		</div>
	);
};

/** A canvas redrawn on every frame by `draw`. */
export const FrameCanvas: React.FC<{
	draw: (ctx: CanvasRenderingContext2D, t: number) => void;
	style?: React.CSSProperties;
	width?: number;
	height?: number;
}> = ({draw, style, width = W, height = H}) => {
	const ref = useRef<HTMLCanvasElement>(null);
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	useLayoutEffect(() => {
		const ctx = ref.current?.getContext('2d');
		if (!ctx) return;
		ctx.setTransform(1, 0, 0, 1, 0, 0);
		ctx.clearRect(0, 0, width, height);
		draw(ctx, frame / fps);
	}, [frame, fps, draw, width, height]);
	return <canvas ref={ref} width={width} height={height} style={{position: 'absolute', left: 0, top: 0, ...style}} />;
};
