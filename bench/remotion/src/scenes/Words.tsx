import React, {useMemo} from 'react';
import {AbsoluteFill} from 'remotion';
import {ease, Finished, Grid, progress, easeInOut, pulseAt, SANS, STARTS, useT} from '../common';

const A = 'Every frame is a function of time';
const B = 'Every pixel is a shader away';
const FONT = '800 96px Inter';

type Placed = {word: string; x: number; w: number};

const layout = (sentence: string): Placed[] => {
	const ctx = document.createElement('canvas').getContext('2d')!;
	ctx.font = FONT;
	const space = ctx.measureText(' ').width;
	const words = sentence.split(' ');
	const widths = words.map((w) => ctx.measureText(w).width);
	const total = widths.reduce((a, b) => a + b, 0) + space * (words.length - 1);
	let x = (1920 - total) / 2;
	return words.map((word, i) => {
		const placed = {word, x, w: widths[i]};
		x += widths[i] + space;
		return placed;
	});
};

/** Pair words that appear in both sentences, in order (an LCS on words). */
const matchWords = (a: Placed[], b: Placed[]) => {
	const n = a.length;
	const m = b.length;
	const L = Array.from({length: n + 1}, () => new Array(m + 1).fill(0));
	for (let i = n - 1; i >= 0; i--)
		for (let j = m - 1; j >= 0; j--)
			L[i][j] = a[i].word === b[j].word ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
	const pairs = new Map<number, number>();
	let i = 0;
	let j = 0;
	while (i < n && j < m) {
		if (a[i].word === b[j].word) {
			pairs.set(i, j);
			i++;
			j++;
		} else if (L[i + 1][j] >= L[i][j + 1]) i++;
		else j++;
	}
	return pairs;
};

const wordBase: React.CSSProperties = {
	position: 'absolute',
	top: 0,
	fontFamily: SANS,
	fontWeight: 800,
	fontSize: 96,
	lineHeight: '116px',
	color: '#fff',
	whiteSpace: 'nowrap',
};

export const Words: React.FC = () => {
	const t = useT();
	const pulse = pulseAt(t + STARTS[1]);
	const morph = progress(t, 3.2, 4.4, easeInOut);
	const {a, b, pairs} = useMemo(() => {
		const a = layout(A);
		const b = layout(B);
		return {a, b, pairs: matchWords(a, b)};
	}, []);
	const matchedB = new Set(pairs.values());

	const colorA = (w: string) => (w === 'function' ? '#f472b6' : w === 'time' ? '#38bdf8' : '#fff');

	let line: React.ReactNode;
	if (morph <= 0) {
		// staggered reveal: reveal_words(250 ms, 140 ms, 500 ms, rise 70)
		line = a.map((p, i) => {
			const e = ease((t - 0.25 - i * 0.14) / 0.5);
			const s = p.word === 'function' ? 1 + 0.06 * pulse : 1;
			return (
				<span
					key={i}
					style={{
						...wordBase,
						left: p.x,
						color: colorA(p.word),
						opacity: e,
						transform: `translateY(${70 * (1 - e)}px) scale(${s})`,
					}}
				>
					{p.word}
				</span>
			);
		});
	} else {
		// morph: shared words travel to their new places, the rest cross-fade
		// through a blur
		const out = a.map((p, i) => {
			const j = pairs.get(i);
			if (j !== undefined) {
				const x = p.x + (b[j].x - p.x) * morph;
				return <span key={`a${i}`} style={{...wordBase, left: x}}>{p.word}</span>;
			}
			return (
				<span
					key={`a${i}`}
					style={{
						...wordBase,
						left: p.x,
						color: colorA(p.word),
						opacity: 1 - morph,
						filter: `blur(${14 * morph}px)`,
						transform: `translateY(${-24 * morph}px)`,
					}}
				>
					{p.word}
				</span>
			);
		});
		const inn = b.map((p, j) =>
			matchedB.has(j) ? null : (
				<span
					key={`b${j}`}
					style={{
						...wordBase,
						left: p.x,
						color: morph >= 1 && p.word === 'shader' ? '#a78bfa' : '#fff',
						opacity: morph,
						filter: morph < 1 ? `blur(${14 * (1 - morph)}px)` : undefined,
						transform: `translateY(${24 * (1 - morph)}px)`,
					}}
				>
					{p.word}
				</span>
			),
		);
		line = [...out, ...inn];
	}
	const glow =
		morph >= 1
			? `drop-shadow(0 0 7px rgba(255,255,255,${0.5 + 0.5 * pulse})) drop-shadow(0 0 14px rgba(167,139,250,${0.5 + 0.5 * pulse}))`
			: undefined;

	return (
		<Finished number="02" name="text" seed={5}>
			<AbsoluteFill style={{background: '#0b1020'}} />
			<Grid color="rgba(255,255,255,0.05)" spacing={80} dx={-40 * t} dy={-20 * t} />
			<div style={{position: 'absolute', left: 0, top: 430, width: 1920, height: 116, filter: glow}}>{line}</div>
			<div
				style={{
					position: 'absolute',
					left: 0,
					top: 760,
					width: 1920,
					height: 60,
					lineHeight: '60px',
					textAlign: 'center',
					fontFamily: SANS,
					fontSize: 34,
					fontWeight: 500,
					color: '#94a3b8',
					opacity: ease((t - 1.6) / 0.6),
				}}
			>
				text that knows its words: reveal, emphasize, morph
			</div>
		</Finished>
	);
};
