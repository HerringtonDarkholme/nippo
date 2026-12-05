import React from 'react';
import {Audio, Composition, staticFile} from 'remotion';
import {linearTiming, TransitionSeries, filmBurn} from '@remotion/transitions';
import {FPS, H, INK, W} from './common';
import {PrepareGate} from './prepare';
import {pageCurl, prism, whipPan} from './transitions';
import {Gather} from './scenes/Gather';
import {Words} from './scenes/Words';
import {Surfaces} from './scenes/Surfaces';
import {Data} from './scenes/Data';
import {Footage} from './scenes/Footage';
import {Depth} from './scenes/Depth';
import {Finale} from './scenes/Finale';

const f = (seconds: number) => Math.round(seconds * FPS);
const cut = (seconds: number) => linearTiming({durationInFrames: f(seconds)});

/** Seven scenes, 6.5 + 6.6 + 6.6 + 6.8 + 4.5 + 6.6 + 8 s minus 3.6 s of overlaps = 42 s. */
export const Showcase: React.FC = () => (
	<PrepareGate>
		<div style={{position: 'absolute', inset: 0, background: INK}}>
			<TransitionSeries>
				<TransitionSeries.Sequence durationInFrames={f(6.5)}>
					<Gather />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={whipPan('left')} timing={cut(0.5)} />
				<TransitionSeries.Sequence durationInFrames={f(6.6)}>
					<Words />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={prism(60)} timing={cut(0.6)} />
				<TransitionSeries.Sequence durationInFrames={f(6.6)}>
					<Surfaces />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={filmBurn({})} timing={cut(0.6)} />
				<TransitionSeries.Sequence durationInFrames={f(6.8)}>
					<Data />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={pageCurl(120)} timing={cut(0.8)} />
				<TransitionSeries.Sequence durationInFrames={f(4.5)}>
					<Footage />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={whipPan('right')} timing={cut(0.5)} />
				<TransitionSeries.Sequence durationInFrames={f(6.6)}>
					<Depth />
				</TransitionSeries.Sequence>
				<TransitionSeries.Transition presentation={prism(120)} timing={cut(0.6)} />
				<TransitionSeries.Sequence durationInFrames={f(8)}>
					<Finale />
				</TransitionSeries.Sequence>
			</TransitionSeries>
			<Audio src={staticFile('showcase-score.wav')} />
		</div>
	</PrepareGate>
);

export const RemotionRoot: React.FC = () => (
	<Composition id="Showcase" component={Showcase} durationInFrames={1260} fps={FPS} width={W} height={H} />
);
