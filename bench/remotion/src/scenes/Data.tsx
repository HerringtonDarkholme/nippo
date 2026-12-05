import React, {useMemo} from 'react';
import {AbsoluteFill} from 'remotion';
import katex from 'katex';
import {Finished, Grid, MONO, progress, easeInOut, easeOut, SANS, useT} from '../common';

// ------------------------------------------------------------ chart

const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'];
const FRAMES = [42, 68, 95, 120, 148];

const BarChart: React.FC<{reveal: number}> = ({reveal}) => {
	const w = 680;
	const h = 380;
	const left = 56;
	const top = 24;
	const bottom = h - 40;
	const plotW = w - left - 10;
	const y = (v: number) => bottom - ((bottom - top) * v) / 160;
	const band = plotW / 5;
	const barW = band * 0.5;
	return (
		<svg width={w} height={h} style={{display: 'block', overflow: 'visible', fontFamily: SANS}}>
			{[0, 50, 100, 150].map((v) => (
				<g key={v}>
					<line x1={left} x2={w - 10} y1={y(v)} y2={y(v)} stroke={v === 0 ? 'rgba(255,255,255,0.35)' : 'rgba(255,255,255,0.08)'} strokeWidth={v === 0 ? 2 : 1} />
					<text x={left - 14} y={y(v) + 7} fill="#94a3b8" fontSize={20} textAnchor="end">
						{v}
					</text>
				</g>
			))}
			{FRAMES.map((v, i) => {
				const local = Math.max(0, Math.min(1, reveal * 1.6 - i * 0.15));
				const e = 1 - Math.pow(1 - local, 3);
				const x = left + band * i + (band - barW) / 2;
				const top = y(v * e);
				return (
					<g key={i}>
						<rect x={x} y={top} width={barW} height={bottom - top} rx={6} fill="#22d3ee" />
						<text x={x + barW / 2} y={top - 12} fill="#e2e8f0" fontSize={22} fontWeight={700} textAnchor="middle" opacity={e}>
							{Math.round(v * e)}
						</text>
						<text x={x + barW / 2} y={bottom + 30} fill="#94a3b8" fontSize={20} textAnchor="middle">
							{DAYS[i]}
						</text>
					</g>
				);
			})}
		</svg>
	);
};

// ------------------------------------------------------------ code morph

const BEFORE = 'fn total(items: List[f64]) -> f64:\n    let sum = 0.0\n    for item in items:\n        sum += item\n    sum';
const AFTER = 'fn total(items: List[f64]) -> f64:\n    items.iter().fold(0.0, fn(sum, item): sum + item)';

type Tok = {text: string; line: number; col: number; color: string};

const KEYWORDS = new Set(['fn', 'let', 'for', 'in']);
const TYPES = new Set(['List']);

const tokenize = (src: string): Tok[] => {
	const out: Tok[] = [];
	src.split('\n').forEach((lineText, line) => {
		const re = /\s+|->|\+=|[A-Za-z_][A-Za-z0-9_]*|\d+\.\d+|\S/g;
		let m: RegExpExecArray | null;
		while ((m = re.exec(lineText))) {
			const text = m[0];
			if (/^\s+$/.test(text)) continue;
			const next = lineText.slice(m.index + text.length);
			let color = '#e2e8f0';
			if (KEYWORDS.has(text)) color = '#c084fc';
			else if (TYPES.has(text)) color = '#fbbf24';
			else if (/^\d/.test(text)) color = '#fb8a6a';
			else if (/^[A-Za-z_]/.test(text) && next.startsWith('(')) color = '#60a5fa';
			else if (['=', '+=', '->', '+'].includes(text)) color = '#7dd3fc';
			else if (/^[^A-Za-z0-9_]/.test(text)) color = '#94a3b8';
			out.push({text, line, col: m.index, color});
		}
	});
	return out;
};

/** Token pairs by longest common subsequence on token text. */
const lcs = (a: Tok[], b: Tok[]) => {
	const n = a.length;
	const m = b.length;
	const L = Array.from({length: n + 1}, () => new Array(m + 1).fill(0));
	for (let i = n - 1; i >= 0; i--)
		for (let j = m - 1; j >= 0; j--) L[i][j] = a[i].text === b[j].text ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
	const pairs: [number, number][] = [];
	let i = 0;
	let j = 0;
	while (i < n && j < m) {
		if (a[i].text === b[j].text) {
			pairs.push([i, j]);
			i++;
			j++;
		} else if (L[i + 1][j] >= L[i][j + 1]) i++;
		else j++;
	}
	return pairs;
};

const SIZE = 27;
const LINE_H = 40.5;

const CodeMorph: React.FC<{p: number; focus: number}> = ({p, focus}) => {
	const {a, b, pairs, charW} = useMemo(() => {
		const ctx = document.createElement('canvas').getContext('2d')!;
		ctx.font = `${SIZE}px "JetBrains Mono"`;
		const a = tokenize(BEFORE);
		const b = tokenize(AFTER);
		return {a, b, pairs: lcs(a, b), charW: ctx.measureText('0').width};
	}, []);
	const pairedA = new Map(pairs.map(([i, j]) => [i, j]));
	const pairedB = new Set(pairs.map(([, j]) => j));
	const base: React.CSSProperties = {position: 'absolute', whiteSpace: 'pre', fontFamily: MONO, fontSize: SIZE, lineHeight: `${LINE_H}px`};
	const dim = (tok: Tok) => (tok.text === 'fold' ? 1 : 1 - 0.65 * focus);
	const nodes: React.ReactNode[] = [];
	a.forEach((tok, i) => {
		const j = pairedA.get(i);
		if (j !== undefined) {
			const to = b[j];
			const x = tok.col * charW + (to.col * charW - tok.col * charW) * p;
			const y = tok.line * LINE_H + (to.line * LINE_H - tok.line * LINE_H) * p;
			nodes.push(
				<span key={`m${i}`} style={{...base, left: x, top: y, color: to.color, opacity: dim(to)}}>
					{tok.text}
				</span>,
			);
		} else if (p < 1) {
			nodes.push(
				<span key={`a${i}`} style={{...base, left: tok.col * charW, top: tok.line * LINE_H - 10 * p, color: tok.color, opacity: 1 - p}}>
					{tok.text}
				</span>,
			);
		}
	});
	b.forEach((tok, j) => {
		if (pairedB.has(j) || p <= 0) return;
		nodes.push(
			<span key={`b${j}`} style={{...base, left: tok.col * charW, top: tok.line * LINE_H + 10 * (1 - p), color: tok.color, opacity: p * dim(tok)}}>
				{tok.text}
			</span>,
		);
	});
	return <div style={{position: 'relative', height: LINE_H * 5}}>{nodes}</div>;
};

// ------------------------------------------------------------ panels

const Panel: React.FC<{w: number; h: number; x: number; y: number; flip: number; side: 'left' | 'right'; children: React.ReactNode}> = ({
	w,
	h,
	x,
	y,
	flip,
	side,
	children,
}) => (
	<div style={{position: 'absolute', left: x, top: y, width: w, height: h, perspective: 1400}}>
		<div
			style={{
				width: w,
				height: h,
				borderRadius: 28,
				background: '#0f172a',
				boxShadow: '0 18px 36px rgba(0,0,0,0.6)',
				padding: 36,
				boxSizing: 'border-box',
				transformOrigin: side === 'left' ? '0% 50%' : '100% 50%',
				transform: `rotateY(${(side === 'left' ? -90 : 90) * (1 - flip)}deg)`,
				opacity: flip > 0 ? 1 : 0,
				backfaceVisibility: 'hidden',
			}}
		>
			{children}
		</div>
	</div>
);

const EULER = katex.renderToString('e^{i\\pi} + 1 = 0', {output: 'html', throwOnError: true});

export const Data: React.FC = () => {
	const t = useT();
	const reveal = progress(t, 0.5, 2.2, easeOut);
	const counter = Math.round(340 * progress(t, 0.8, 2.6, easeOut));
	const code = progress(t, 1.8, 3.4, easeInOut);
	const focus = progress(t, 3.8, 4.4);
	const title: React.CSSProperties = {fontFamily: SANS, fontSize: 34, fontWeight: 700, color: '#fff', lineHeight: '41px'};
	return (
		<Finished number="04" name="charts, code and math" seed={11}>
			<AbsoluteFill style={{background: '#070b15'}} />
			<Grid color="rgba(255,255,255,0.04)" spacing={60} />
			<Panel x={110} y={200} w={780} h={580} flip={progress(t, 0.1, 0.8, easeOut)} side="left">
				<div style={title}>Charts</div>
				<div style={{height: 18}} />
				<BarChart reveal={reveal} />
				<div style={{height: 18}} />
				<div style={{position: 'relative', height: 78}}>
					<span style={{fontFamily: SANS, fontSize: 64, fontWeight: 800, color: '#86efac', lineHeight: '78px'}}>{counter}</span>
					<span style={{position: 'absolute', left: 150, top: 26, fontFamily: SANS, fontSize: 28, color: '#94a3b8'}}>frames rendered</span>
				</div>
			</Panel>
			<Panel x={910} y={200} w={900} h={580} flip={progress(t, 0.35, 1.05, easeOut)} side="right">
				<div style={title}>Code that morphs</div>
				<div style={{height: 24 + 40}} />
				<CodeMorph p={code} focus={focus} />
				<div style={{fontFamily: SANS, fontSize: 26, color: '#94a3b8', marginTop: 24 + 110 - 40, opacity: focus}}>
					tokens keep their identity through the edit
				</div>
			</Panel>
			<div
				style={{
					position: 'absolute',
					left: 0,
					top: 860,
					width: 1920,
					textAlign: 'center',
					fontSize: 72 / 1.21, // .katex scales by 1.21em
					color: '#f9a8d4',
					opacity: progress(t, 2.4, 3.0),
					filter: 'drop-shadow(0 0 8px rgba(244,114,182,0.6)) drop-shadow(0 0 16px rgba(244,114,182,0.6))',
				}}
				dangerouslySetInnerHTML={{__html: EULER}}
			/>
		</Finished>
	);
};
