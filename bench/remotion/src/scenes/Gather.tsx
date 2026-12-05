import React, {useCallback, useMemo} from 'react';
import {AbsoluteFill} from 'remotion';
import {Aurora, ease, Finished, FrameCanvas, INK, pulseAt, RevealWords, rng, SANS, STARTS, useT} from '../common';
import {usePrepared} from '../prepare';

const easeInOutQuad = (u: number) => {
	const v = Math.max(0, Math.min(1, u));
	return v < 0.5 ? 2 * v * v : 1 - Math.pow(-2 * v + 2, 2) / 2;
};

/** Ambient dust: slow drifting, twinkling dots across the frame. */
const makeDust = (seed: number, count: number) => {
	const r = rng(seed);
	return Array.from({length: count}, () => ({
		x: r() * 1920,
		y: r() * 1080,
		vx: (r() - 0.5) * 14,
		vy: -4 - r() * 10,
		size: 0.6 + r() * 1.6,
		phase: r() * Math.PI * 2,
		speed: 0.6 + r() * 1.6,
	}));
};

/** A spark burst: streaks thrown out from a point, slowing and fading. */
const makeSparks = (seed: number, count: number) => {
	const r = rng(seed);
	return Array.from({length: count}, () => {
		const a = -Math.PI / 2 + (r() - 0.5) * Math.PI * 1.6;
		const v = 300 + r() * 900;
		return {
			born: r() * 0.3,
			life: 0.6 + r() * 0.9,
			vx: Math.cos(a) * v,
			vy: Math.sin(a) * v,
			w: 1 + r() * 2,
		};
	});
};

export const Gather: React.FC = () => {
	const t = useT();
	const p = usePrepared();
	const pulse = pulseAt(t + STARTS[0]);
	const dust = useMemo(() => makeDust(9, 260), []);
	const sparks = useMemo(() => makeSparks(23, 320), []);

	// 3200 particles flying from a 700 px scatter into the sampled text pixels,
	// plus dust and the spark burst, all drawn on one canvas per frame.
	const draw = useCallback(
		(ctx: CanvasRenderingContext2D, time: number) => {
			// dust
			ctx.fillStyle = '#a5b4fc';
			for (const d of dust) {
				const x = (((d.x + d.vx * time) % 1920) + 1920) % 1920;
				const y = (((d.y + d.vy * time) % 1080) + 1080) % 1080;
				ctx.globalAlpha = 0.25 + 0.45 * (0.5 + 0.5 * Math.sin(time * d.speed + d.phase));
				ctx.beginPath();
				ctx.arc(x, y, d.size, 0, Math.PI * 2);
				ctx.fill();
			}
			// particle assembly, sample(200 ms, 1800 ms, #e0f2fe, 2.4)
			const fade = 1 - Math.max(0, Math.min(1, (time - 1.75) / 0.15));
			if (fade > 0) {
				const {tx, ty, sx, sy, delay} = p.particles;
				ctx.fillStyle = '#e0f2fe';
				ctx.globalAlpha = fade;
				for (let i = 0; i < tx.length; i++) {
					const u = easeInOutQuad((time - 0.2 - delay[i]) / (1.6 - delay[i]));
					const x = sx[i] + (tx[i] - sx[i]) * u;
					const y = sy[i] + (ty[i] - sy[i]) * u;
					ctx.beginPath();
					ctx.arc(x, y, 1.2, 0, Math.PI * 2);
					ctx.fill();
				}
			}
			// sparks from (960, 470), starting at 2.0 s, Lavish
			const st = time - 2.0;
			if (st > 0 && st < 2.0) {
				ctx.strokeStyle = '#7dd3fc';
				ctx.lineCap = 'round';
				for (const s of sparks) {
					const a = st - s.born;
					if (a <= 0 || a > s.life) continue;
					const k = a / s.life;
					const drag = (1 - Math.exp(-2.5 * a)) / 2.5;
					const x = 960 + s.vx * drag;
					const y = 470 + s.vy * drag + 240 * a * a;
					const vx = s.vx * Math.exp(-2.5 * a);
					const vy = s.vy * Math.exp(-2.5 * a) + 480 * a;
					ctx.globalAlpha = 1 - k;
					ctx.lineWidth = s.w;
					ctx.beginPath();
					ctx.moveTo(x, y);
					ctx.lineTo(x - vx * 0.03, y - vy * 0.03);
					ctx.stroke();
				}
			}
			ctx.globalAlpha = 1;
		},
		[dust, sparks, p],
	);

	const landed = t >= 1.6;
	const textIn = Math.max(0, Math.min(1, (t - 1.6) / 0.25));
	const glowR = 18 + 14 * pulse;
	const glowA = 0.55 + 0.45 * pulse;
	const sweep = easeInOutCubic((t - 2.1) / 1.0);
	const titleStyle: React.CSSProperties = {
		position: 'absolute',
		left: 530,
		top: 300,
		fontFamily: 'Inter',
		fontWeight: 900,
		fontSize: 330,
		lineHeight: '400px',
		whiteSpace: 'nowrap',
	};
	return (
		<Finished number="01" name="particles" seed={3}>
			<AbsoluteFill style={{background: INK}} />
			<Aurora palette="midnightCyan" seed={4} opacity={0.35 + 0.4 * ease((t - 1.6) / 1.0)} />
			<FrameCanvas draw={draw} />
			{landed ? (
				<div
					style={{
						...titleStyle,
						color: '#e0f2fe',
						opacity: textIn,
						filter:
							t >= 2.0
								? `drop-shadow(0 0 ${glowR / 2}px rgba(56,189,248,${glowA})) drop-shadow(0 0 ${glowR}px rgba(56,189,248,${glowA * 0.8}))`
								: undefined,
					}}
				>
					nippo
				</div>
			) : null}
			{t >= 2.1 && t <= 3.2 ? (
				// light sweep: a bright band clipped to the glyphs
				<div
					style={{
						...titleStyle,
						color: 'transparent',
						backgroundImage: `linear-gradient(105deg, rgba(255,255,255,0) ${-60 + 160 * sweep}%, rgba(255,255,255,0.95) ${-30 + 160 * sweep}%, rgba(255,255,255,0) ${0 + 160 * sweep}%)`,
						backgroundClip: 'text',
						WebkitBackgroundClip: 'text',
						opacity: 0.6,
					}}
				>
					nippo
				</div>
			) : null}
			<RevealWords
				text="motion graphics, written in code"
				start={2.6}
				stagger={0.11}
				duration={0.45}
				rise={30}
				style={{
					position: 'absolute',
					left: 0,
					top: 760,
					width: 1920,
					height: 80,
					lineHeight: '80px',
					textAlign: 'center',
					fontFamily: SANS,
					fontSize: 46,
					fontWeight: 500,
					color: '#bae6fd',
				}}
			/>
		</Finished>
	);
};

function easeInOutCubic(u: number) {
	const v = Math.max(0, Math.min(1, u));
	return v < 0.5 ? 4 * v * v * v : 1 - Math.pow(-2 * v + 2, 3) / 2;
}
