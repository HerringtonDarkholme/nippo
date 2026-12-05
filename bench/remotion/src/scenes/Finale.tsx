import React, {useCallback, useMemo} from 'react';
import {AbsoluteFill, spring, useCurrentFrame, useVideoConfig} from 'remotion';
import {ThreeCanvas} from '@remotion/three';
import * as THREE from 'three';
import {TextGeometry} from 'three/examples/jsm/geometries/TextGeometry.js';
import {Aurora, ease, Finished, FrameCanvas, INK, pulseAt, RevealWords, rng, SANS, STARTS, useT} from '../common';
import {usePrepared} from '../prepare';
import {rimPhong} from '../three-util';

const FEATURES = ['particles', 'text morphs', 'glass', 'transitions', 'charts', 'code', 'math', 'footage', '3D', 'a score in code'];

const FOV = 20;
const DIST = 540 / Math.tan(((FOV / 2) * Math.PI) / 180);

/** Extruded "NIPPO" (Inter Black, 64 deep) swinging in on a spring. */
const Title: React.FC = () => {
	const {titleFont} = usePrepared();
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	const geo = useMemo(() => {
		const g = new TextGeometry('NIPPO', {
			font: titleFont,
			size: 220,
			depth: 64,
			curveSegments: 10,
			bevelEnabled: true,
			bevelThickness: 3,
			bevelSize: 2,
			bevelSegments: 3,
		});
		g.computeBoundingBox();
		const bb = g.boundingBox!;
		g.translate(-(bb.max.x + bb.min.x) / 2, -(bb.max.y + bb.min.y) / 2, -(bb.max.z + bb.min.z) / 2);
		return g;
	}, [titleFont]);
	const mat = useMemo(() => rimPhong({color: '#38bdf8', shininess: 70, specular: new THREE.Color(0.7, 0.7, 0.7), rim: 0.5}), []);
	const width = useMemo(() => {
		geo.computeBoundingBox();
		return geo.boundingBox!.max.x - geo.boundingBox!.min.x;
	}, [geo]);
	const s = spring({frame: frame - 5, fps, config: {damping: 13, stiffness: 110, mass: 1}});
	const t = frame / fps;
	const scale = 1100 / width;
	return (
		<group position={[0, 140, 0]}>
			<mesh
				geometry={geo}
				material={mat}
				scale={scale * (0.75 + 0.25 * s)}
				rotation={[0.55 * (1 - s) + 0.06, -1.35 * (1 - s) + 0.1 + 0.03 * Math.sin(t * 0.8), 0.3 * (1 - s)]}
				visible={frame >= 5}
			/>
		</group>
	);
};

/** The comet along a cubic orbit, 14 trail samples over 320 ms, glowing. */
const orbit = (u: number) => {
	const p0 = [260, 640];
	const p1 = [500, 120];
	const p2 = [1420, 120];
	const p3 = [1660, 520];
	const v = 1 - u;
	const a = v * v * v;
	const b = 3 * v * v * u;
	const c = 3 * v * u * u;
	const d = u * u * u;
	return [a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1]];
};

const Comet: React.FC = () => {
	const draw = useCallback((ctx: CanvasRenderingContext2D, t: number) => {
		if (t > 2.0) return;
		for (let k = 13; k >= 0; k--) {
			const ts = t - (0.32 * k) / 13;
			if (ts < 0) continue;
			const [x, y] = orbit(ease(ts / 1.6));
			const fade = (1 - ease((ts - 1.6) / 0.4)) * (1 - k / 14);
			ctx.globalAlpha = fade;
			ctx.fillStyle = '#fde68a';
			ctx.beginPath();
			ctx.arc(x, y, 18, 0, Math.PI * 2);
			ctx.fill();
			ctx.fillStyle = '#fff';
			ctx.beginPath();
			ctx.arc(x, y, 8, 0, Math.PI * 2);
			ctx.fill();
		}
		ctx.globalAlpha = 1;
	}, []);
	return <FrameCanvas draw={draw} style={{filter: 'drop-shadow(0 0 8px rgba(253,230,138,0.9)) drop-shadow(0 0 16px rgba(253,230,138,0.9))'}} />;
};

const CONFETTI_COLORS = ['#f472b6', '#38bdf8', '#fde68a', '#34d399', '#a78bfa', '#fb923c'];

const Confetti: React.FC = () => {
	const pieces = useMemo(() => {
		const r = rng(77);
		return Array.from({length: 360}, () => {
			const a = -Math.PI / 2 + (r() - 0.5) * Math.PI * 1.1;
			const v = 120 + r() * 380;
			return {
				born: 1.0 + r() * 0.4,
				life: 1.6 + r() * 1.0,
				vx: Math.cos(a) * v,
				vy: Math.sin(a) * v,
				spin: (r() - 0.5) * 18,
				flip: 3 + r() * 9,
				w: 8 + r() * 8,
				h: 4 + r() * 5,
				color: CONFETTI_COLORS[Math.floor(r() * CONFETTI_COLORS.length)],
			};
		});
	}, []);
	const draw = useCallback(
		(ctx: CanvasRenderingContext2D, t: number) => {
			for (const p of pieces) {
				const a = t - p.born;
				if (a <= 0 || a > p.life) continue;
				const drag = (1 - Math.exp(-1.8 * a)) / 1.8;
				const x = 960 + p.vx * drag;
				const y = 380 + p.vy * drag + 90 * a * a;
				ctx.globalAlpha = 1 - ease((a - p.life + 0.5) / 0.5);
				ctx.fillStyle = p.color;
				ctx.setTransform(1, 0, 0, 1, x, y);
				ctx.rotate(p.spin * a);
				ctx.scale(1, Math.cos(p.flip * a));
				ctx.fillRect(-p.w / 2, -p.h / 2, p.w, p.h);
			}
			ctx.setTransform(1, 0, 0, 1, 0, 0);
			ctx.globalAlpha = 1;
		},
		[pieces],
	);
	return <FrameCanvas draw={draw} />;
};

const Chip: React.FC<{i: number}> = ({i}) => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	const grow = spring({frame: frame - (2.6 + 0.07 * i) * fps, fps, config: {stiffness: 260, damping: 18, mass: 1}});
	return (
		<div
			style={{
				position: 'absolute',
				left: 145 + (i % 5) * 330,
				top: 800 + Math.floor(i / 5) * 90,
				width: 300,
				height: 64,
				borderRadius: 32,
				background: 'rgba(17,24,39,0.9)',
				transform: `scale(${Math.max(0, grow)})`,
				opacity: Math.max(0, Math.min(1, grow * 1.5)),
				display: 'flex',
				alignItems: 'center',
				justifyContent: 'center',
				fontFamily: SANS,
				fontSize: 28,
				fontWeight: 650,
				color: '#fff',
			}}
		>
			{FEATURES[i]}
		</div>
	);
};

export const Finale: React.FC = () => {
	const t = useT();
	const pulse = pulseAt(t + STARTS[6]);
	const out = 1 - ease((t - 7.0) / 1.0);
	return (
		<AbsoluteFill>
			<AbsoluteFill>
				<Finished number="07" name="all of it" seed={19}>
					<AbsoluteFill style={{background: INK}} />
					<Aurora palette="midnightCyan" seed={31} opacity={0.6 + 0.3 * pulse} />
					<ThreeCanvas
						width={1920}
						height={1080}
						style={{position: 'absolute', left: 0, top: 0}}
						camera={{fov: FOV, near: 100, far: 20000, position: [0, 0, DIST]}}
						gl={{antialias: true, alpha: true}}
					>
						<ambientLight intensity={0.6} />
						<directionalLight position={[-1400, 600, 1200]} intensity={2.2} />
						<directionalLight position={[1000, -200, 800]} intensity={0.5} color="#bae6fd" />
						<Title />
					</ThreeCanvas>
					<Confetti />
					<RevealWords
						text="write motion · render video"
						start={1.7}
						stagger={0.12}
						duration={0.45}
						rise={26}
						style={{
							position: 'absolute',
							left: 0,
							top: 690,
							width: 1920,
							height: 70,
							lineHeight: '70px',
							textAlign: 'center',
							fontFamily: SANS,
							fontSize: 48,
							fontWeight: 600,
							color: '#e0f2fe',
						}}
					/>
					{FEATURES.map((_, i) => (
						<Chip key={i} i={i} />
					))}
				</Finished>
				{/* fade to ink: an overlay rather than opacity on the subtree, which
				    the HTML-in-canvas capture of the entering transition did not
				    pick up reliably frame to frame */}
				<AbsoluteFill style={{background: INK, opacity: 1 - out}} />
			</AbsoluteFill>
			<Comet />
		</AbsoluteFill>
	);
};
