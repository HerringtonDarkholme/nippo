import React, {useMemo} from 'react';
import {Aurora, beatsAt, ease, Finished, pulseAt, rng, SANS, STARTS, useT} from '../common';
import {levelAt, usePrepared} from '../prepare';

/** Seeded scatter with a minimum spacing (dart throwing), like patterns.scatter. */
const scatter = (n: number, w: number, h: number, minDist: number, seed: number) => {
	const r = rng(seed);
	const pts: {x: number; y: number}[] = [];
	let tries = 0;
	while (pts.length < n && tries < 20000) {
		tries++;
		const x = r() * w;
		const y = r() * h;
		if (pts.every((p) => (p.x - x) ** 2 + (p.y - y) ** 2 >= minDist * minDist)) pts.push({x, y});
	}
	return pts;
};

const BEAD_COLORS = ['#34d399', '#38bdf8', '#f472b6'];

export const Surfaces: React.FC = () => {
	const t = useT();
	const global = t + STARTS[2];
	const pulse = pulseAt(global);
	const beat = beatsAt(global);
	const {audio} = usePrepared();
	const level = levelAt(audio, global);

	const {dots, reach} = useMemo(() => {
		const dots = scatter(70, 700, 220, 34, 5);
		const d = dots.map((p) => Math.hypot(p.x - 350, p.y - 110));
		const max = Math.max(...d);
		return {dots, reach: d.map((v) => v / max)};
	}, []);

	// 30 beads spaced evenly by arc length along a 41-point sine polyline
	const wave = Array.from({length: 41}, (_, k) => ({x: k * 40, y: 50 * Math.sin(k * 0.35 + t * 2)}));
	const seg: number[] = [0];
	for (let k = 1; k < wave.length; k++) seg.push(seg[k - 1] + Math.hypot(wave[k].x - wave[k - 1].x, wave[k].y - wave[k - 1].y));
	const total = seg[seg.length - 1];
	const beads = Array.from({length: 30}, (_, i) => {
		const s = (total * i) / 29;
		let k = 1;
		while (k < seg.length - 1 && seg[k] < s) k++;
		const u = (s - seg[k - 1]) / (seg[k] - seg[k - 1]);
		const a = wave[k - 1];
		const b = wave[k];
		return {x: a.x + (b.x - a.x) * u, y: a.y + (b.y - a.y) * u, angle: Math.atan2(b.y - a.y, b.x - a.x)};
	});

	const back = (
		<>
			<Aurora palette="midnightCyan" seed={3} />
			{/* ring of 24 ticks, the lit one stepping on every beat */}
			<div
				style={{
					position: 'absolute',
					left: 1450,
					top: 560,
					transform: `rotate(${t * 0.2}rad)`,
					filter: `drop-shadow(0 0 5px rgba(103,232,249,${0.4 + 0.6 * pulse})) drop-shadow(0 0 10px rgba(103,232,249,${0.4 + 0.6 * pulse}))`,
				}}
			>
				{Array.from({length: 24}, (_, i) => {
					const lit = i === beat % 24;
					return (
						<div
							key={i}
							style={{
								position: 'absolute',
								left: -7,
								top: -34,
								width: 14,
								height: 68,
								borderRadius: 7,
								background: lit ? '#fde68a' : 'rgba(103,232,249,0.5)',
								transform: `rotate(${(i / 24) * 360}deg) translateY(-190px) scale(${lit ? 1 + 0.6 * pulse : 1})`,
								transformOrigin: '7px 34px',
							}}
						/>
					);
				})}
			</div>
			{/* scattered dots rippling in from the middle */}
			<svg style={{position: 'absolute', left: 1090, top: 120, overflow: 'visible'}} width={700} height={220}>
				{dots.map((d, i) => (
					<circle key={i} cx={d.x} cy={d.y} r={9} fill="#a78bfa" opacity={ease((t - 0.3 - reach[i] * 1.2) / 0.4)} />
				))}
			</svg>
			{/* beads along the wave */}
			<div style={{position: 'absolute', left: 160, top: 940}}>
				{beads.map((b, i) => (
					<div
						key={i}
						style={{
							position: 'absolute',
							left: b.x - 11,
							top: b.y - 4,
							width: 22,
							height: 8,
							borderRadius: 4,
							background: BEAD_COLORS[i % 3],
							transform: `rotate(${b.angle}rad)`,
						}}
					/>
				))}
			</div>
		</>
	);

	return (
		<Finished number="03" name="surfaces and sound" seed={7}>
			{back}
			{/* glass: frosted backdrop blur over the live art, with a refracting rim */}
			<div
				style={{
					position: 'absolute',
					left: 150,
					top: 260,
					width: 780,
					height: 480,
					borderRadius: 44,
					backdropFilter: 'blur(26px) saturate(1.3) brightness(1.15)',
					WebkitBackdropFilter: 'blur(26px) saturate(1.3) brightness(1.15)',
					background: 'linear-gradient(160deg, rgba(255,255,255,0.24), rgba(255,255,255,0.13) 60%, rgba(255,255,255,0.17))',
					boxShadow: 'inset 0 0 0 1.5px rgba(255,255,255,0.28), inset 0 0 20px rgba(255,255,255,0.12), 0 20px 50px rgba(0,0,0,0.25)',
				}}
			/>
			<div
				style={{
					position: 'absolute',
					left: 220,
					top: 330,
					width: 640,
					fontFamily: SANS,
					fontSize: 58,
					fontWeight: 750,
					lineHeight: 1.2,
					color: '#fff',
				}}
			>
				Glass over a live backdrop
			</div>
			<div
				style={{
					position: 'absolute',
					left: 222,
					top: 500,
					width: 640,
					fontFamily: SANS,
					fontSize: 30,
					lineHeight: 1.3,
					color: 'rgba(255,255,255,0.85)',
				}}
			>
				The ring steps on every beat of the score, which nippo wrote too.
			</div>
			<div style={{position: 'absolute', left: 222, top: 640, width: 636, height: 18, borderRadius: 9, background: 'rgba(255,255,255,0.15)'}} />
			<div style={{position: 'absolute', left: 222, top: 640, width: 18 + 618 * level, height: 18, borderRadius: 9, background: '#fde68a'}} />
		</Finished>
	);
};
