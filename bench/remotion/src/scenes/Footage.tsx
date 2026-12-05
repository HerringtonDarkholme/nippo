import React from 'react';
import {AbsoluteFill, Freeze, OffthreadVideo, staticFile} from 'remotion';
import {Aurora, Finished, progress, easeOut, SANS, useT} from '../common';

const SRC = staticFile('footage.mp4');
const TW = 520;
const TH = 292.5;

/** One clip of the footage, rounded, labeled, flipping in from the top. */
const Tile: React.FC<{x: number; k: number; label: string; children: React.ReactNode}> = ({x, k, label, children}) => {
	const t = useT();
	const flip = progress(t, 0.15 + 0.2 * k, 0.85 + 0.2 * k, easeOut);
	return (
		<div style={{position: 'absolute', left: x, top: 400, width: TW, height: TH + 60, perspective: 1200}}>
			<div
				style={{
					transformOrigin: '50% 0%',
					transform: `rotateX(${-90 * (1 - flip)}deg)`,
					opacity: flip > 0 ? 1 : 0,
					backfaceVisibility: 'hidden',
				}}
			>
				<div style={{width: TW, height: TH, borderRadius: 22, overflow: 'hidden'}}>{children}</div>
				<div style={{marginTop: 22, marginLeft: 4, fontFamily: SANS, fontSize: 28, fontWeight: 700, color: '#fff', lineHeight: '34px'}}>
					{label}
				</div>
			</div>
		</div>
	);
};

const videoStyle: React.CSSProperties = {width: TW, height: TH, objectFit: 'cover', display: 'block'};

export const Footage: React.FC = () => {
	const t = useT();
	// The scene is 4.5 s, so the source never wraps: forward plays 0..4.5 s,
	// half speed 0..2.25 s, reversed 5.8..1.3 s (frame-accurate seeks).
	const back = 5.8 - (t % 5.8);
	return (
		<Finished number="05" name="footage" seed={13}>
			<AbsoluteFill style={{background: '#0c0a1d'}} />
			<Aurora palette="ember" seed={8} opacity={0.45} />
			<div
				style={{
					position: 'absolute',
					left: 0,
					top: 200,
					width: 1920,
					height: 100,
					lineHeight: '100px',
					textAlign: 'center',
					fontFamily: SANS,
					fontSize: 72,
					fontWeight: 800,
					color: '#fff',
				}}
			>
				One file, three clocks
			</div>
			<Tile x={140} k={0} label="forward">
				<OffthreadVideo src={SRC} muted style={videoStyle} />
			</Tile>
			<Tile x={700} k={1} label="half speed">
				<OffthreadVideo src={SRC} muted playbackRate={0.5} style={videoStyle} />
			</Tile>
			<Tile x={1260} k={2} label="reversed">
				<Freeze frame={Math.round(back * 30)}>
					<OffthreadVideo src={SRC} muted style={videoStyle} />
				</Freeze>
			</Tile>
		</Finished>
	);
};
