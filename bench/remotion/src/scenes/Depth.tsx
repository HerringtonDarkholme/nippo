import React, {useMemo} from 'react';
import {AbsoluteFill} from 'remotion';
import {ThreeCanvas} from '@remotion/three';
import * as THREE from 'three';
import {Aurora, ease, Finished, SANS, useT} from '../common';
import {rimPhong} from '../three-util';

/** The nippo bottle profile: (radius, y) with y growing downward. */
const profile = (): [number, number][] => {
	const pts: [number, number][] = [
		[0, 200],
		[70, 200],
		[78, 194],
		[80, 182],
	];
	for (let k = 1; k < 72; k++) pts.push([80, 182 - 2 * k]);
	for (let k = 1; k < 17; k++) {
		const u = k / 16;
		const s = u * u * (3 - 2 * u);
		pts.push([80 - 52 * s, 40 - 100 * u]);
	}
	pts.push([28, -110], [33, -112], [33, -126], [0, -126]);
	return pts;
};

const BLUE = new THREE.Color('#1d4ed8');
const PINK = new THREE.Color('#f472b6');
const WHITE = new THREE.Color('#f8fafc');

const makeBottle = () => {
	// lathe(points, segments = 128), y flipped so up is up
	const pts = profile().map(([x, y]) => new THREE.Vector2(x, -y));
	const geo = new THREE.LatheGeometry(pts, 128);
	const pos = geo.getAttribute('position');
	const colors = new Float32Array(pos.count * 3);
	for (let i = 0; i < pos.count; i++) {
		const x = pos.getX(i);
		const y = -pos.getY(i);
		const z = pos.getZ(i);
		const onLabel = y > 70 && y < 172 && Math.abs(Math.atan2(z, x)) < 1.9;
		const c = !onLabel ? BLUE : y > 112 && y < 128 ? PINK : WHITE;
		colors[i * 3] = c.r;
		colors[i * 3 + 1] = c.g;
		colors[i * 3 + 2] = c.b;
	}
	geo.setAttribute('color', new THREE.BufferAttribute(colors, 3));
	geo.computeVertexNormals();
	// fitted: centered on its bounding box
	geo.computeBoundingBox();
	const bb = geo.boundingBox!;
	geo.translate(0, -(bb.max.y + bb.min.y) / 2, 0);
	return geo;
};

// A perspective camera where one world unit is one pixel at the target.
const FOV = 20;
const DIST = 540 / Math.tan(((FOV / 2) * Math.PI) / 180);
const TILT = 0.2;

const Bottle: React.FC<{t: number}> = ({t}) => {
	const geo = useMemo(makeBottle, []);
	const mat = useMemo(() => rimPhong({vertexColors: true, color: '#ffffff', shininess: 110, specular: new THREE.Color(0.9, 0.9, 0.9), rim: 0.55}), []);
	const scale = 2.44;
	return (
		<group position={[-280, 0, 0]}>
			<mesh geometry={geo} material={mat} scale={scale} rotation={[0, (t / 5) * Math.PI * 2 + 0.7 * Math.PI, 0]} castShadow receiveShadow />
			<mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -163 * scale - 1, 0]} receiveShadow>
				<planeGeometry args={[2400, 2400]} />
				<shadowMaterial opacity={0.35} />
			</mesh>
		</group>
	);
};

export const Depth: React.FC = () => {
	const t = useT();
	const shown = ease((t - 0.4) / 0.7);
	return (
		<Finished number="06" name="depth" seed={17}>
			<AbsoluteFill style={{background: '#060914'}} />
			<Aurora palette="midnightCyan" seed={21} opacity={0.5} />
			<ThreeCanvas
				width={1920}
				height={1080}
				shadows
				style={{position: 'absolute', left: 0, top: 0}}
				camera={{fov: FOV, near: 100, far: 20000, position: [0, DIST * Math.sin(TILT) - 20, DIST * Math.cos(TILT)]}}
				gl={{antialias: true, alpha: true}}
			>
				<ambientLight intensity={0.55} />
				<directionalLight
					position={[-900, 1400, 1400]}
					intensity={2.4}
					castShadow
					shadow-mapSize-width={1024}
					shadow-mapSize-height={1024}
					shadow-camera-left={-900}
					shadow-camera-right={900}
					shadow-camera-top={900}
					shadow-camera-bottom={-900}
					shadow-camera-near={100}
					shadow-camera-far={5000}
				/>
				<directionalLight position={[1200, 300, 600]} intensity={0.6} color="#93c5fd" />
				<Bottle t={t} />
			</ThreeCanvas>
			<div
				style={{
					position: 'absolute',
					left: 1120 + 40 * (1 - shown),
					top: 400,
					opacity: shown,
					fontFamily: SANS,
					fontSize: 76,
					fontWeight: 800,
					color: '#fff',
					whiteSpace: 'nowrap',
					lineHeight: '92px',
				}}
			>
				Depth, when it helps
			</div>
			<div
				style={{
					position: 'absolute',
					left: 1124 + 40 * (1 - shown),
					top: 510,
					width: 640,
					opacity: shown,
					fontFamily: SANS,
					fontSize: 32,
					color: '#bfdbfe',
					lineHeight: 1.3,
				}}
			>
				lathed and extruded meshes, lit in WGSL, framed so they never leave their circle
			</div>
		</Finished>
	);
};
