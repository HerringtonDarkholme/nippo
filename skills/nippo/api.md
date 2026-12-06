# nippo by Job

Every name here is in `dep.nippo`. For a signature and its documentation,
run `hd doc dep.nippo.NAME` (a method: `hd doc dep.nippo.Clip`, then find
it on the page). Where a nippo example shows the job, it is named; they are
in [`src/examples/`](https://github.com/HerringtonDarkholme/nippo/tree/examples/src/examples).

## The Video

| Name | What |
| --- | --- |
| `Video::new(target, rate, duration, background, fonts)` | a video; then `.scene(view)` or `.picture(clip)` |
| `Target::landscape_1080p()`, `portrait_1080p()`, `square_1080p()`, `sized(w, h)` | the frame; `.safe_social()` and `.inset(margin)` set the safe area |
| `Rate::new(30, 1)` | frames per second, as a fraction |
| `.images([...])`, `.audio(clip)`, `.markers([...])` | what the video draws and plays |
| `.verify([Check::...])` | checks `check` and `render` enforce: `no_missing_glyphs`, `text_inside_canvas`, `text_inside_safe_area`, `captions_inside_safe_area`, `captions_cover_speech`, `no_silent_asset_failures`, `no_overlap(a, b)`, `stable_layout(id)`, `chart_labels_do_not_overlap(id)`, `chart_domain_contains_data(id)`, `same_result_for_shuffled_frames` |
| `.color(ColorPipeline::linear_working_to_sdr())` | blend in linear light |
| `.loudness(...)` | the mix's loudness target |
| `Project { name, about, build, fonts }` | what `main.hd` lists; `build!` returns the videos, `$ Preparing` |
| `command_line!([...])`, `Commands` | `main`'s whole body |

## Time

| Name | What |
| --- | --- |
| `ms(n)`, `sec(n)` | a `Time`; add, subtract, and multiply by `i64` |
| `now()` | the frame's time on the nearest clock |
| `progress(start, end, ease=.EaseOut)` | 0 → 1 across a window; `Ease`: `.Linear`, `.EaseIn`, `.EaseOut`, `.EaseInOut`, `.Bezier(...)`, steps |
| `Spring { stiffness, damping, mass }.at(elapsed)` | a spring's value, 0 → 1; `.settle()` is when it rests |
| `Track::new([Key { at, value, ease }])`, `.sample(t)` | keyframes; any value with `Lerp` |
| `stagger(start, step, index)` | when item `index` starts |
| `mix(from, to, t)` | between two values |

## Drawing

| Name | What |
| --- | --- |
| `text(content, size=, weight=, color=, font=, max_width=, align=, tracking=, leading=)` | wrapped text in a loaded family |
| `number(value, format=, size=)` | tabular figures, for counters |
| `rect`, `circle`, `ellipse`, `rounded_rect`, `path`, `stroke`, `geometry` | shapes; `Paint` may be `linear(...)` or `radial(...)` gradients |
| `row`, `column`, `stack`, `canvas(w, h)`, `group`, `spacer` | layout, each with a trailing block of children |
| `.translate`, `.scale`, `.rotate`, `.opacity`, `.pad`, `.background`, `.center_in(w, h)`, `.clip(w, h)`, `.id(name)` | on any drawn child |
| `.reveal_words(start, step, each)`, `.style_words(select, ...)`, `.shift_words(...)` | word-by-word text motion |
| `.mask(shape)`, `.clip_path(outline)`, `.blend(Blend)` | compositing |

## Clips and Timelines

| Name | What |
| --- | --- |
| `Clip::from_view(duration, view)` | a view on its own clock, from 0 |
| `series(clips, overlap=, transition=)` | one after another; `Transition`: `.Cut`, `.Fade`, `wipe_transition(from=.Left)`, others in `transitions.hd` |
| `parallel([at(start, clip), ...])` | layered, each placed |
| `.speed`, `.reverse`, `.trim`, `.freeze`, `.loop_for`, `.hold`, `.retime(TimeMap, duration)` | retiming |
| `.echo(count, spacing, decay)`, `.trail(length)`, `.motion_blur()` | samples at other times |
| `.look(look)`, `.look_over_time(fn)` | a look on the whole clip |
| `clip.show()` | draw a clip inside a view |

## Looks and Shaders

| Name | What |
| --- | --- |
| `blur`, `glow`, `shadow`, `tint`, `chromatic` | `.look(glow(24.0, strength=0.6))` |
| `light_sweep`, `light_rays`, `film_finish(FilmPreset, seed)` | light and grain |
| `wipe`, `ink_reveal`, `liquid_reveal`, `card_flip`, `luma_mask` | reveals, driven by a `progress` |
| `.shade(wgsl, params=[...], reach=)` | your own WGSL `fn kernel(p: vec2<f32>) -> vec4<f32>`; read pixels with `source(p)`, parameters with `param(i)`. `effects.hd` |
| `shader(...)` | a node drawn wholly by WGSL (backgrounds, 3D-looking objects). `construct/depth.hd` |

## The Project's Files

Prepared in `build!`, with `?` on each:

| Name | What |
| --- | --- |
| `FontSet::of([FontFace { family, path, hash }])` | fonts: `.ttf`, `.otf`, `.ttc` |
| `prepare_image!(path)` → `Still`, `.draw(width=)` | PNG or JPEG; list it in `.images([...])` |
| `prepare_footage!(path)` → `Footage`, `.play(width=)`, `.sound()` | a video file. `footage.hd`, `wall.hd` |
| `audio_file!(path)` → `AudioClip` | any audio ffmpeg reads; `.at(t)`, `.from(t)`, `.gain_db(db)`, `.fade_out(t)` |
| `prepare_svg!(path)` → `Svg`, `.draw(fn(id, node) -> Node)`; `trace(node, fraction)` | an SVG, its parts by id; draw-on strokes. `diagram.hd` |

## Charts, Code, Math, Speech, Particles

| Name | What | Example |
| --- | --- | --- |
| `BarChart`, `Column`, `Table` | charts from validated data | `data_story.hd` |
| `code(...)`, `CodeStyle`, `prepare_code_morph!` | highlighted code and code that morphs | `walkthrough.hd` |
| Typst math | formulas typeset once | `formula.hd` |
| `voiceover!`, `Voice`, `SpeechSegment`, `captions`, `CaptionStyle` | narration and captions | `explainer.hd` |
| `particles`, `prepare_particle_assembly`, `ParticleEffect` | text that gathers from points | `assembly.hd` |
