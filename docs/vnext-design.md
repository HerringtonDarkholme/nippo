# Nippo vNext: Consolidated Design

**A single design specification, API proposal, set of examples and research reference.** The proposed authoring model is ordinary hd functions with typed inputs and explicit local time, supported by a coherent library of motion and visual effects. Most framework logic stays in hd over a thin native primitive host and the existing Vello/WebGPU path.

The design sections specify the recommended product. The research appendices describe reference tools and their limitations; those capabilities are not implementation commitments. All proposed examples are included in this file. No companion document or example archive is required to read the proposal.

## Contents

1. [Product decision and scope](#1-product-decision-and-scope)
2. [Authoring model](#2-authoring-model-ordinary-functions-and-reusable-video-components)
3. [Time, animation, identity and semantic content](#3-time-animation-identity-and-semantic-content)
4. [Visual effects and depth](#4-visual-effects-and-depth)
5. [Content, templates and asset preparation](#5-content-templates-and-asset-preparation)
6. [Agent authoring and verification](#6-agent-authoring-and-verification)
7. [Canonical API reference](#7-canonical-api-reference)
8. [Architecture and rendering pipeline](#8-architecture-and-rendering-pipeline)
9. [Roadmap, risks and open questions](#9-roadmap-risks-and-open-questions)
10. [Four complete example videos](#10-four-complete-example-videos)

- [Appendix A: Ten ideas worth stealing](#appendix-a-ten-ideas-worth-stealing)
- [Appendix B: Comparison matrix across twelve concepts](#appendix-b-comparison-matrix-across-twelve-concepts)
- [Appendix C: Tool reference, real APIs and documented pain points](#appendix-c-tool-reference-real-apis-and-documented-pain-points)

## 1. Product decision and scope

Nippo is a code-first video library in hd. Its primary authoring unit is a reusable visual component: an ordinary function of local time and typed inputs that returns structured visual content. The standard library supplies typography, layout, motion, media and polished effects through the same model.

The two product goals are **faster measured rendering/export than a matched contemporary Remotion baseline** and **richer ready-to-use visual effects with less authoring work**. These are measurable goals, not claims established by the survey. The user's existing approximately 350 fps at 1080p and competitor ratios were not independently reproduced.

### Required boundaries

- hd is the authoring language and owns most framework logic: composition, layout, animation, effect recipes, media requests, scheduling and cache policy.
- Rendering is GPU-based. The existing Vello/WebGPU path remains a useful primitive; no CPU raster fallback is proposed.
- Native code provides narrow execution capabilities: shaping, GPU resources/batches, codecs and output sinks.
- Frame evaluation is pure and independently sampleable. External I/O, generation and expensive asset preparation happen before rendering.
- Authors make videos with content, motion and effects. GPU programming and a general 3D scene framework are outside the normal authoring surface.
- Browser compatibility, interactive editor/timeline UI and external editor-project interoperability are out of scope. Ordinary images, fonts, audio, video and vector assets remain in scope.

Professional tools inform the visual capabilities and compositing semantics. Their UI, project formats and native frameworks are not proposed dependencies. The supplied [HTML-in-Canvas gallery](https://chrome.dev/html-in-canvas/), [community index](https://github.com/GoogleChromeLabs/css-web-ui-demos/blob/main/html-in-canvas/awesome-html-in-canvas.md) and [Chrome explanation](https://developer.chrome.com/docs/web-platform/html-in-canvas) establish a visual reference: rich content should be able to refract, ripple, fold and participate in polished motion.

### Evidence status

The research snapshot is **December 4, 2026**. Nippo was inspected at commit [`025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a`](https://github.com/HerringtonDarkholme/nippo/tree/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a). Source and documentation were read; the surveyed software and proposed examples were not executed or benchmarked. Every hd API beyond the audited current implementation is a proposal. External snippets identify real documented APIs or explicitly labeled UI controls. Issue reports establish failure modes, not prevalence; historical or fixed issues are labeled. Unverified capabilities are marked rather than inferred.

## 2. Authoring model: ordinary functions and reusable video components

### What to learn from Remotion's React interface

Remotion's documentation explicitly identifies reuse, parameterization and nested composition as benefits of React. Its frame API supplies time separately. These real fragments illustrate the distinction:

```tsx
const frame = useCurrentFrame();
```

```tsx
<Title color="#0b84f3">Hello</Title>
```

`Title` is the ordinary component defined in the composition guide. The first fragment supplies time; the second reuses a visual with different inputs. [Composing components](https://www.remotion.dev/docs/composing), [core rendering idea](https://www.remotion.dev/docs/idea).

The historical motivation also included reusing development skills and web graphics facilities such as CSS, SVG and Canvas. This explains the fit for Remotion's initial audience, without proving an intrinsic performance advantage or universal simplicity. [Creator interview, 4:05–6:12](https://syntax.fm/show/550/supper-club-remotion-react-video-with-jonny-burger/transcript).

| Transferable benefit | Nippo expression |
|---|---|
| Reuse one visual implementation | Ordinary named hd function |
| Vary content, data and style | Typed props and defaults |
| Nest visuals at several levels | Function calls, child lists, row/column/canvas |
| Generate content from data | Ordinary loops, conditionals and formatting |
| Reuse motion at another time | Explicit local Frame supplied by a Clip |
| Share and customize designs | Readable standard-library components and examples |

Remotion expects basic React/web knowledge; Nippo should assume neither that familiarity nor professional-compositing expertise. Teach one rule: **the function describes what appears, its frame tells it when, and its arguments supply content and style.** [Remotion support policy](https://www.remotion.dev/docs/support).

An explicit frame also avoids implicit animation clocks. Remotion warns that timers and CSS animations do not fit independently requested, potentially out-of-order frames. Nippo already has the desired sampling contract. [Frame-driven animation](https://www.remotion.dev/docs/troubleshooting/css-animations).

### Core concepts

| Concept | Contract |
|---|---|
| `Frame` | Explicit local sample time and duration/frame metadata |
| `Node` | Rich immutable visual description for one sample, retaining semantic children and effect order |
| Props | Typed content, data and styling inputs |
| Prepared assets | Immutable font/media/analysis/layout/correspondence handles |
| `Clip` | Duration/domain plus a retained pure view that can be sampled at other times |
| `Video` | Picture, audio, target and delivery/verification policy |

A component is not a special class. `Composition::series` and `parallel` combine clips and return clips. Layer/placement records and tracks are useful when their specific capabilities are needed; they are not prerequisites for a first title. Grouping does not itself flatten content into pixels.

There are two composition axes: **space**, through layout and nested functions; and **time**, through clips, placement, overlap and retiming. A component can participate in both.

### A first reusable component

Proposed hd-like API:

```hd
struct HeadlineProps:
    label: string
    width: f64
    color: Color

fn headline(f: Frame, p: HeadlineProps) -> Node:
    text(p.label, size=96.0, weight=700.0,
        max_width=p.width, color=p.color)
        .reveal_words(time=f.time(), start=ms(0),
            stagger=ms(90), fade=ms(240))
        .look(glow(radius=20.0, strength=0.3, color=p.color))
```

The agent supplies content, timing and appearance without calculating each word's position. `reveal_words` preserves layout. The underlying selector/motion model becomes relevant when a custom variation needs it.

To manipulate the entire component in time, retain its view:

```hd
intro := Clip::from_view(duration=sec(3),
    view=fn(f): headline(f, props))
picture := Composition::series([intro, explanation, outro],
    overlap=ms(400), transition=Transition::film_burn(seed=7))
```

Construct reusable clips during video assembly, not afresh on every frame. Ordinary scene code can call `headline(f, props)` directly.

### Progressive customization

The library should let an agent use a polished component, adjust typed inputs, compose additional operations, then adapt its ordinary hd implementation. Remotion Elements provide a useful precedent: they copy component source that can be restyled, retimed and rewritten. [Elements](https://www.remotion.dev/docs/elements).

Avoid an opaque catalogue with a new native implementation for every variation. Also avoid making selectors, image graphs and shader concepts the introductory vocabulary. Start with content, layout, motion, clips and functions; expose the deeper operations when needed.

## 3. Time, animation, identity and semantic content

### Time and sampling

`Frame.time()` is the mapped **local sample time**, not always output index divided by frame rate. Placement maps parent time into a clip; retiming maps destination time into source time. Source duration metadata stays with that source. Output index is separate delivery metadata.

Use rational `Time`/`Rate` for boundaries and signed subframe offsets for shutter sampling. Editorial spans are half-open. Legacy integer-index callbacks remain frame-quantized through an explicit adapter; retiming cannot manufacture continuous motion from integer-only branches.

Provide trim, speed, reverse, freeze, loop and ping-pong as destination-to-source maps. Integrate a speed curve to obtain source time; multiplying current time by current speed is wrong. Non-invertible maps such as freezes and loops cannot promise a unique inverse for captions or events.

Prepare speech/media durations before video assembly and lock their results. `series` duration is the sum minus explicit overlaps; `parallel` is the maximum child end. Missing source samples use a declared transparent/hold/loop/error policy. Resolve cyclic duration dependencies before rendering.

### Animation

Keep direct `f.progress`, tween and analytical spring helpers. Add optional immutable `Track[T]` curves with per-segment easing, cubic Bézier curves, step/hold, explicit extrapolation and pure derived values. Springs need a fixed duration or a named settling tolerance; they do not have an automatic exact physical finish.

Stagger maps stable element order to local time offsets. Path motion distinguishes parameter progress from arc-length progress and specifies orientation/cusp behavior. Prepared audio envelopes can drive values. Two treatments writing the same property need defined replace/add/multiply/transform-composition rules.

An optional sequential `Score` builder records tracks and markers once, then yields immutable data. It can read like `to; wait; to` without replaying a coroutine to every requested frame. Basic components never require a Score. Motion Canvas's flow and Theatre's typed properties are useful references, not runtime models Nippo must adopt. [Motion Canvas flow](https://motioncanvas.io/docs/flow/), [Theatre core](https://www.theatrejs.com/docs/latest/api/core).

### A Node cannot reconstruct its generating function

Glow, a mask or an ordinary warp can consume a Node. Echo and motion blur require the retained timed source. This distinction should appear in signatures and useful diagnostics, without creating two competing beginner effect catalogues.

For example, image effects can lift pointwise over a Clip. `Fx::echo` accepts a Clip. Applying echo to an already sampled Node should suggest wrapping the original view and duration.

For speed factor 2 and echo spacing Δ, order is observable:

- `echo(speed(C, 2), Δ)` samples `C(2t − 2kΔ)`.
- `speed(echo(C, Δ), 2)` samples `C(2t − kΔ)`.

Motion blur samples its input scope over that scope's shutter interval. `blur(translate(freeze(C)))` can blur the translation; `translate(blur(freeze(C)))` cannot. Temporal effects never depend on whichever output frame rendered previously.

### Duration, holds and transitions

Extending a lower third should ordinarily extend its hold rather than stretch the entrance. Word stagger contributes to natural completion time. Prepared declarations can report this exactly; arbitrary callbacks receive sampled checks unless they declare timing expectations.

Effects report natural tails but preserve declared duration by default. Explicit inclusion/padding may extend it. A particle effect ends after its final birth plus lifetime. Silent duration changes would move later shots.

A transition combines two already sampled images and progress; the composition chooses both source times. For a 5-second A and 4-second B with 1-second overlap, B starts at 4 seconds and total duration is 8 seconds. At output `4 + u`, sample A at `4 + u`, B at `u`, and progress `u / 1s`. Endpoint short-circuiting must avoid requesting an exclusive-end source when it contributes nothing.

Keep core picture clips and audio signals separately typed. A footage convenience can pair them for trim/speed with explicit pitch policy. J/L cuts are different audio/picture spans. Ripple editing can be a pure list transformation when needed; a full NLE or interchange layer is unnecessary.

### Preserve meaning before pixels

Text retains source spans, words, shaped clusters and layout. Code retains token spans and correspondence. Charts retain keyed marks. Paths retain contours, arc length and tangents. These enable meaningful selection and attachment before image treatment.

AE separates text selection from the properties being animated; its expression-selector default includes `selectorValue * textIndex/textTotal`. This supports reusable selection/treatment operations. [AE text animators](https://helpx.adobe.com/after-effects/desktop/animating-text/text-animation/animating-text.html).

Text-specific builders may infer a `TextNode` capability and convert to Node. `.fx` wraps its input as a general image operation. Later text edits do not silently move through prior raster effects. A recipe exposes its content stage through typed inputs or public helper functions:

```hd
fn neon_treatment(content: Node, color: Color) -> Node:
    content.look(glow(radius=20.0, strength=0.3, color=color))

fn emphasized_headline(f: Frame, p: HeadlineProps) -> Node:
    accent := 1.0 + 0.12 * f.progress(ms(800), ms(1100), ease=.EaseOut)
    content := text(p.label, size=96.0, weight=700.0,
        max_width=p.width, color=p.color)
        .reveal_words(time=f.time(), start=ms(0), stagger=ms(90), fade=ms(240))
        .style_words(select=.Last, scale=accent)
    neon_treatment(content, p.color)
```

`style_words` changes selected words' presentation after layout, with scale around each word's center and no reflow. The text remains meaningful until its conversion to Node. Dynamic selectors need validation when static types cannot establish the selected capability.

### Identity and morphing

Use scoped data keys, source spans and prepared particle IDs. Reused components get distinct instance scopes. IDs support matching and diagnostics; every spacer does not need a name. Seeds depend on stable identities rather than traversal order.

| Operation | Correspondence and preparation | Failure policy |
|---|---|---|
| Layout/shared-element morph | Resolve keyed endpoint layouts in the same target | Explicit enter/leave for unmatched IDs |
| Text/code morph | Match source/token spans; shape both endpoints; deterministic tie-breaking | Fade unmatched parts and allow match overrides |
| Path morph | Align contours, winding, start points and compatible segments | Error or explicit crossfade when topology is incompatible |

FLIP-style animation resolves declared endpoints, not the previous rendered frame. Reflow across aspect ratios may require endpoint text-layout morphs; stretching glyphs is not an automatic substitute. Code matching is semantic token correspondence, not a claim of a general AST transformation. Math should expose named subexpressions alongside exported geometry. [Shiki Magic Move](https://shiki.style/packages/magic-move), [maintainer explanation](https://antfu.me/posts/shiki-magic-move), [Manim matching TeX](https://docs.manim.community/en/stable/reference/manim.animation.transform_matching_parts.TransformMatchingTex.html).

## 4. Visual effects and depth

### A coherent effect library

| Family | Initial usable results | Reusable operations |
|---|---|---|
| Titles/captions | Word rise, emphasis, neon, lower third, karaoke | Semantic selection, stagger, paint, glow |
| Reveals/transitions | Ink, liquid, luma, whip, prism, film burn | Masks, displacement, two-input mixing, exact endpoints |
| Light/atmosphere | Sweeps, glints, rays, dust, sparks, confetti | Threshold/blur, overlays, finite emission, lifetime curves |
| Textures/finishing | Grain, duotone, halftone, paper/print, film/analog | Procedural/image maps, grade, compositing |
| Surface/deformation | Glass cards, lenses, ripple, heat haze, fold/curl | Explicit backdrop, spatial maps, deformation |
| Temporal | Speed ramps, stutter, echoes, trails, selective blur | Source-time requests and bounded accumulation |
| Patterns | Logo walls, cascading cards, radial/path repetition | Stable distributions plus indexed motion |
| Optional depth | Extruded title and model/product shots | Bounded prepared geometry and shot recipes |

Every built-in declares source kinds, defaults/units, logical and paint bounds, alpha/color handling, time dependencies, seeds, endpoint/hold behavior and quality/cost choices. A named preset is ordinary hd composition over these operations, with a manageable artistic parameter surface. Sapphire's editable combined treatments and Particular's lifetime curves are useful precedents. [Sapphire S_Effect](https://borisfx.com/documentation/sapphire/ae/effect/), [Particular curves](https://help.maxon.net/rg/en-us/Content/html/09-Trapcode-Particular-using-curves.html).

SVG import should normalize a documented supported subset of paths, fills, strokes, dashes and transforms. Path booleans and trimming are geometry operations; they do not require CPU rasterization. Arbitrary alpha/luma masks, feathering and blend modes belong in the compositing library. The core exposes a small set of image operations (blur, user WGSL pixel kernels, blend modes, alpha masks, isolated scopes). Named effects are library code over them, in a bundled library and in projects alike. Nippo's users are agents and can write shaders; the core must not be the only place a new effect can come from.

### Particle assembly is a recipe with stable correspondence

Prepare a stable point set from a source fill or edge and retain the exact source appearance. Derive scattered positions from the same point IDs, evaluate trajectories, apply lifetime/progress appearance, then crossfade to the exact source. This removes sampling artifacts; typography still determines readability.

The simple proposed interface is:

```hd
assembly := prepare_particle_assembly!(source=prepared_title,
    count=2400, scatter_radius=220.0, seed=41)?
art := assembly.sample(time=f.time(), start=ms(200), duration=ms(1100),
    color=hex("#67e8f9"), radius=1.4)
    .look(glow(radius=12.0, strength=0.35))
```

The default handoff occupies the last 200 ms; too-short durations are diagnosed. An editable lower-level recipe demonstrates how a variation remains local:

```hd
fn gather(f: Frame, a: ParticleAssembly, word_stagger: Time) -> Node:
    settle := ms(200) + word_stagger * (a.word_count - 1) + ms(900)
    motes := particles(a.points,
        position=fn(p):
            delay := word_stagger * p.word_index
            u := f.progress(ms(200) + delay, ms(1100) + delay, ease=.EaseOut)
            lerp(p.start, p.target, u),
        radius=1.4, color=hex("#67e8f9"))
        .look(glow(radius=12.0, strength=0.35))
    handoff := f.progress(settle, settle + ms(200))
    canvas(a.width, a.height, [
        motes.opacity(1.0 - handoff), a.source.opacity(handoff),
    ])
```

Changing `word_stagger` from zero to 70 ms changes arrival order and the calculated handoff consistently. The enclosing clip explicitly includes that duration plus a hold. This assumes nonempty prepared text; a logo uses a declared grouping. Batch particle data rather than crossing the native boundary per particle. Standard motion may use packaged kernels; custom pure callbacks need not automatically compile to WGSL.

Particular's Text/Mask emitter documents faces/edges, sequential path/letter emission, and birth-time versus current-frame source sampling. These justify source and attachment semantics, not a claim that every Particular simulation is directly seekable. [Text/Mask emitter](https://help.maxon.net/rg/en-us/Content/html/21-Trapcode-Particular-emitter-text-mask-emitter.html).

### Liquid text, glass and depth

A liquid neon reveal composes shaped words, staggered progress, an organic mask, a bright boundary rim, glow and settling motion. Changing selection, mask or treatment should produce a new look without another native effect implementation. These are image/motion recipes, not promises of fluid simulation.

A glass panel takes an explicit same-time background value and region. Reuse the same backdrop branch in the scene, then composite the panel label afterward to keep it sharp. Reject cycles; never read whichever pixels happened to be drawn earlier. The supplied prism/page-curl examples are references for these kinds of treatments. [Prism demo source](https://github.com/GoogleChromeLabs/css-web-ui-demos/blob/main/html-in-canvas/public/demos/fluid-prism-text.html), [deformation source](https://github.com/GoogleChromeLabs/css-web-ui-demos/blob/main/html-in-canvas/public/js/webgl-deformable-page.js).

Depth is introduced as bounded shot capability: `ProductShot::turntable(model, duration=sec(5), turn=Angle::degrees(60), lighting=.Softbox)` rotates the subject with fixed framing; camera orbit is a separately named operation. Document model normalization, supported materials and alpha. Product shots remain ordinary timed visuals that can be captioned, masked and retimed.

### Compositing laws

- **Written order matters.** Mask-then-glow selects emission; glow-then-mask clips the halo.
- **Scope matters.** `node.fx` consumes that node's combined image and isolates it when necessary. A row-level glow differs from one glow per child.
- **Transforms matter.** Scaling an already glowing result scales its halo; applying glow after scale uses the effect radius at the transformed scope. Optimizations preserve this result.
- **Group opacity differs from child opacity.** Two opaque children individually at 50% yield 75% alpha at their overlap; an opaque combined group at 50% stays 50% there.
- **Grouping, isolation and caching are different.** Caching never changes blend behavior, resolution or semantics.
- **Bounds are explicit.** Glow/blur expand paint bounds without changing layout bounds; crops are deliberate operations.

Echo consumes a Clip. Define `count` as delayed copies in addition to the current image; delayed copy k has weight `decay^k`. Default accumulation is source-over, oldest to newest, with the current image on top; outside-source samples are transparent. Default duration is preserved; `tail=.Include` adds `count × spacing`. Exact final holds belong outside the echo or use an explicit blend ramp to zero. Nuke's real count convention differs, reinforcing the need for a documented contract. [TimeEcho](https://learn.foundry.com/nuke/content/reference_guide/time_nodes/timeecho.html).

## 5. Content, templates and asset preparation

### Typography, math and captions

Preserve font identity, language/direction, spans, features, variation axes, source-to-cluster mappings and logical/visual ordering. A Unicode scalar, grapheme, shaping cluster and glyph are not interchangeable. Default animation should preserve ligatures and combining sequences. Font metric/wrapping changes require explicit reshaping or endpoint morphing. [HarfBuzz clusters](https://harfbuzz.github.io/working-with-harfbuzz-clusters.html).

Bundle a small pinned font manifest and support hash-locked imports. Report missing glyphs, substitutions and fallback. Kinetic type should include word/line reveals, staggered entrances, emphasis and counters with stable number formatting/tabular figures.

Use Typst as a preparation adapter for math and document fragments: source plus pinned compiler/packages/fonts produces vector geometry and bounds. CPU typesetting is compatible with GPU-only rasterization. Preserve named subexpressions for animation. Typst math is not LaTeX; a LaTeX adapter is a separate capability. [Typst math](https://typst.app/docs/reference/math/), [SVG export](https://typst.app/docs/reference/svg/).

Captions consume prepared word timing, display text and optional confidence. Separate spoken/normalized text from presentation. Group by punctuation and dwell time, enforce configurable safe areas and line limits, and support both burned-in output and SRT/VTT export.

### Data and diagrams

Provide typed tables/series, scales, axes, ticks, charts, counters and annotations. Keep values distinct from animated coordinates. Bar charts normally start at zero; logarithmic scales reject invalid values. Stable domains and labels are essential to honest comparisons. Store source-value metadata for checks without OCR.

Start diagram layout with trees/layered graphs, ports, routed edges and named groups. Prepare expensive constraint solutions, retain their seed/version/output, and animate matched endpoints. Do not rerun a nondeterministic optimizer during every frame. [Penrose API](https://penrose.cs.cmu.edu/docs/ref/api), [constraints](https://penrose.cs.cmu.edu/docs/ref/constraints).

### Typed templates and aspect ratios

A template is typed props, optional effectful preparation and pure video construction for a target. Its schema drives input validation and batch rendering. Stable batch IDs determine seeds and output names; manifests retain inputs and asset/effect hashes.

16:9, 9:16 and 1:1 variants should share asset bytes but resolve different layouts. Reflow diagrams, labels and captions; reframe subjects. Scaling a finished landscape image is insufficient. Safe areas are named configurable presets, not a universal platform constant. [Remotion parameterization](https://www.remotion.dev/docs/parameterized-rendering), [metadata calculation](https://www.remotion.dev/docs/calculate-metadata).

### Generated media are prepared assets

Generation, TTS, transcription and analysis use explicit capabilities during preparation. They return immutable bytes plus metadata and timing. Their results are not reconstructed from a seed during rendering.

| Asset source | Verified interface in the research snapshot | Retained output |
|---|---|---|
| Generated images | BFL `POST /v1/flux-2-pro` | Bytes, request/model record, dimensions and color/alpha metadata |
| Generated footage | Runway `client.imageToVideo.create(...).waitForTaskOutput()` | Downloaded media, duration/time base, reference inputs |
| Timed TTS | ElevenLabs `POST /v1/text-to-speech/{voice_id}/with-timestamps` | Audio and original/normalized alignment |
| Known-script alignment | ElevenLabs `POST /v1/forced-alignment` | Audio/text correspondence and corrections |
| Music | ElevenLabs `POST /v1/music` | Audio, actual duration and request/model metadata |

Sources: [BFL quickstart](https://help.bfl.ai/articles/8446125349-quickstart-guide), [Runway SDK](https://docs.dev.runwayml.com/guides/using-the-api/), [TTS timing](https://elevenlabs.io/docs/api-reference/text-to-speech/convert-with-timestamps), [forced alignment](https://elevenlabs.io/docs/api-reference/forced-alignment/create/), [music](https://elevenlabs.io/docs/api-reference/music/compose).

Provider adapters select verified current capabilities rather than hardcoding model policy into the core. Transcription is distinct from aligning known text; alignment is not diarization. A seed does not guarantee regenerated bytes, and temporary provider URLs are not durable assets. Download, hash and retain the results. Fake capabilities return the same typed fixtures for tests. No provider quality comparison was performed.

## 6. Agent authoring and verification

### A coherent library and canonical documentation

Ship compatible typography scales, spacing, palettes, caption treatments and motion rhythms. Defaults carry choices such as glow falloff, padding, finite particle life and a readable final hold. Keep artistic controls small, typed, named and unit-aware. Avoid silently shrinking illegible text or compressing long word sequences into unreadable motion.

Each component includes editable hd source, signature/defaults, a usage example, duration behavior, reference frames, a short reference clip and quality/cost notes. Generate schemas and reference information from one typed registry where practical. A small canonical introduction should teach components and local time before advanced selectors/tracks. [Remotion agent skills](https://www.remotion.dev/docs/agents/skills).

### Preparation, build and evaluation

1. Validate typed props and resolve asset capabilities.
2. Prepare/lock fonts, media, narration, analysis and correspondence.
3. Construct the pure Video and any retained clips/curves.
4. Inspect/check declared structure and sample chosen frames/intervals.
5. Render with the same locked inputs and record actual validation coverage.

`view` has no network/filesystem reads, wall-clock animation or mutable random stream. The language's effect signatures enforce this boundary; fakes provide controlled preparation metadata. Purity does not make arbitrary callbacks statically inspectable or automatically cacheable.

### Iteration without an editor UI

Extend the existing render/still/sheet/lint workflow with semantic inspection, short interval rendering, visual diffs, profiling and an effect catalogue. A persistent CLI worker/watch mode may keep caches warm and emit updated clips. Source remains authoritative. No live timeline, code/keyframe round-trip or interactive app is required.

Checks operate at several levels:

- **Static/preflight:** input types, missing resources, duplicate scoped IDs, bad ranges, duration cycles and unsupported operations.
- **Structural samples:** text overflow, caption coverage, clipping, invisible required content, invalid values, morph endpoints and chart domains.
- **Temporal samples:** cuts, cue boundaries, first/last frames, morph extrema, effect tails and peak overlap; render short clips for motion review.
- **Comparisons:** semantic trees/display lists, pixel diffs and shuffled/repeated/reverse sampling within a documented GPU tolerance.
- **Vision review:** readability, composition and unintended artifacts; fallible evidence, not proof of every frame.

Errors identify source location, component/effect/clip ID, time, expected/actual values and a correction. For example:

```text
headline: word entrance ends at 2.13 s; clip ends at 1.50 s.
Extend the clip, reduce the stagger, or choose fit=CompressStagger.

echo expects a timed source; headline(f, props) is one frame.
Wrap the view with Clip::from_view(duration=..., view=...).
```

Prepared helpers can report exact natural duration; arbitrary callbacks may need declared expectations and sampled checks. Static typing cannot prove all runtime layouts fit. Cross-device pixel equality is not guaranteed by a seed and asset hash alone.

### Evaluate agent revisions

Test a fresh agent with a constrained versioned reference. Ask it to create a narrated card, reuse it, change aspect ratio, emphasize one word, customize a particle recipe and repair an overflow/timing failure. Measure compile retries, invented API calls, defects, repair time/tokens and accepted visual quality separately. Treat React familiarity and professional-editor knowledge as experimental variables. A useful abstraction must survive revisions, not only generate one attractive template.

## 7. Canonical API reference

**Status:** All `nippo.vnext` names in this reference and the four accompanying examples are proposed. The examples have not been compiled or rendered. The prelude is a design specification, not a published package. Existing hd conventions—ordinary functions, typed records, `:=`, named arguments, `List[T]`, fallible `!` calls and `?`—remain the authoring language.

### Changes from type-checking the skeleton

The skeleton in `src/` type-checks these signatures, and `src/examples/` holds the four §10 examples rewritten against them. Writing them in real hd changed the API in these places:

- **`Frame` is a requirement, not a parameter.** A view or builder that animates declares `$ Frame` and reads `now()`, `progress(start, end, ease)`, `last_sample_time()` or `clip_length()`. Views are `fn() -> Node $ Frame`, and `headline(p)` replaces `headline(f, p)`. A clip installs its own `Frame` provider for what it draws, so delayed, retimed and echoed children see their own clocks. `clip.show()` draws a nested clip at the current time. Time-aware library calls read the frame themselves: `reveal_words`, `captions`, `Background::aurora`, `film_finish` and particle emitters no longer take a `time` argument. The row also tells the renderer something: a builder without `$ Frame` can't change over time, so its result can be cached across frames. **Measured:** looking up the provider costs about 3 ns more per call than passing a struct (5.3 ns vs 2.2 ns, over 20M calls). That's about 0.6 µs for a frame making 200 `progress()` calls.
- **Retimed clips keep the frame grid only for whole-frame shifts.** Offsets, loops and ping-pongs by a whole number of frames stay on it. Speed changes and freezes drop it, and then `last_sample_time()` refuses rather than guessing.
- **First light (2026-12-05).** `src/examples/first_light.hd` renders end to end through clips, local time, word reveals, echo, speed and fades. Looped to 1,320 frames at 1080p it renders in 3.86 s (340 fps; hd builds a frame in 0.03 ms, and about 2.4 s is spent waiting on x264). The old renderer did its 1,320-frame intro in 4.48 s (295 fps) on the same machine. The scenes differ, so this is a sanity check, not a benchmark. Both are bound by the encoder.
- **Effects on the GPU (#1).**
  - **How scopes work:** an `.fx` scope is drawn by Vello into a pooled offscreen texture (sides rounded up to 64 px). It runs its passes on the GPU and is registered back into Vello as an image drawn under the scope's transform. (The first version baked glow and shadow into the blur shader; see "Effects are library code" below.)
  - **Alpha:** Vello writes straight alpha, so the pass premultiplies on read and converts back on write.
  - **Masks:** alpha masks and wipes need no offscreen pass. They are Vello layers with `DestIn`/`DestOut` composition.
  - **Stills** (`nippo still effects`) show both laws. Glow-then-wipe cuts the halo, wipe-then-glow wraps the wiped edge. A row's glow differs from a glow on each child, whose halos spill over their neighbours.
  - **Measured** at 1,320 frames, 1080p, x264 `veryfast`:

    | Effects a frame | fps | Limited by |
    |---|---|---|
    | 0 | 342–353 | encoder |
    | 1 glow | 324–341 | encoder |
    | 3 (glow, shadow, glow) | 287–294 | GPU, 1.9 s waiting |
    | 4, one nested | 212–216 | GPU, 3.2 s waiting |

    The plain vector path did not slow down.
  - **What it costs:** skipping the compute pass leaves the nested case at 266 fps. So about 1.6 ms a frame is the extra Vello render per scope, and 0.9 ms is the blur. Precomputing weights instead of calling `exp` per tap changed nothing measurable.
  - **Batching (#8):** decoding now collects scopes instead of drawing each at once. Every scope at one nesting depth is packed into a shared atlas, drawn by one Vello render, and blurred in one compute submission, deepest depth first. Results match the unbatched stills within 4/255. Before and after:

    | Effects a frame | Before | After |
    |---|---|---|
    | 0 | 342–353 fps | 342–354 fps |
    | 1 glow | 324–341 fps | 332–349 fps |
    | 3 | 287–294 fps | 326–339 fps (encoder-bound again) |
    | 4, one nested | 212–216 fps | 281–289 fps |

    The nested case still waits 2.4 s on the GPU, because each depth costs one render. Downsampling large radii is the next lever if a scene needs it.
- **Effects are library code (2026-12-05).** The core keeps blur, user WGSL kernels, blend modes, alpha masks and isolation. Glow, shadow, light sweep, card flip, film finish, ink and liquid reveals and luminance masks are hd functions in `pkg.looks`. The lab shows all of them plus a kernel written in the example itself.
  - **Passes:** a scope's passes ping-pong between half-float textures. It loads from the atlas (premultiplying), runs its blurs and kernels in order, then stores to the 8-bit straight-alpha texture Vello draws.
  - **Timing:** the same as the built-in version for 0, 1 and 3 effects (331–357, 337–342 and 328–341 fps). The nested case drops from 281–289 to 263–268 fps. `shadow` draws its source twice, so the inner glow's scope runs twice; #10 reuses identical scopes.
- **Identical scopes reuse one result (#10).**
  - **Ordering:** scopes are processed by height (leaves first; a scope's height is one more than the tallest scope inside it) instead of nesting depth. Height depends only on a scope's contents, so identical scopes always fall in the same batch.
  - **Matching:** the decoder fingerprints each scope's encoding without its placement transform. An identical scope later in the frame drops what it queued and draws the first one's result.
  - **Result:** nested went from 263–268 fps to 317–327 fps, faster than the built-in version's 281–289; 3 effects measured 322–343 fps.
- **`Time` counts flicks** (1/705,600,000 s) as an `i64`. Every common video and audio rate, NTSC rates included, lands on whole flicks. Boundaries are exact without a general rational type, and times order, add and hash as integers.
- **No implicit conversion.** hd has no implicit `TextNode → Node`. `text(...)` returns a `Node` with a `Text` variant. `reveal_words`, `style_words` and `focus_source` are `Node` methods that reach text or code through layout and paint wrappers. Past an image operation they give an `Invalid` node, which preflight reports with a fix. This check happens at preflight, not in the type checker.
- **Echo is a `Clip` method** (`clip.echo(count, spacing, decay, tail)`), not `Fx::echo`. The signature alone shows that echo needs a clip. `clip.fx(effect)` lifts an image effect over every sample.
- **A clip is data, not a closure of closures.** `Clip` is a tree with a view function at each leaf, plus retime, lift, echo, blur and placement nodes. It can be inspected and cached by its structure.
- **`series`, `parallel`, `at` and `clip.then(...)` are free functions and methods**, not `Composition::...`.
- **`Target.inset()` and `.safe_social()` return a `Target`** with a new safe area. `.safe()` returns the `Rect`. This fixes the mismatch in §10.3 and §10.4.
- **`captions(..., area=...)`**: `box` is a prelude name in hd and can't be a parameter.
- **`validate(ok, message)` is a plain call.** `!` marks waiting in hd, and validation doesn't wait.
- **Provider traits declare their rows.** `AssetRead.read!` needs `$ FsRead`, and `Speech.speak!` needs `$ Http + FsRead`. Preparation uses the row aliases `Reading` and `Speaking`.
- **The native boundary is `Shaper`, `Gpu`, `Media` and `Output`**, as `@host` traits in `src/native/mod.hd`. `Output.finish!` returns a byte count; the encoder writes the granted file itself.
- **A `Project`** pairs a name with `build!: fn!() -> Result[List[Video], PrepareError] $ Speaking + Reading`. The CLI finds projects in a registry.
- **The explainer uses one clip per narration cue.** Each beat counts its own local time, and the title and caption layers span the whole video. The other three examples are single continuous shots and stay single views.

### Ordinary functions are the entry point

A reusable video component is a function returning a node:

```hd
fn heading(f: Frame, label: string) -> Node:
    text(label, size=80.0, color=Color::white())
        .opacity(f.progress(ms(0), ms(300)))
```

Call it inside `row`, `column` or `canvas`. Typed props provide content, styling and defaults; ordinary loops and conditionals generate variations. No component registration, hook rules, mutable animation lifecycle or editor document is required.

Each complete example has three stages:

1. `prepare!(props)` returns immutable `Prepared` values. Declared capabilities permit asset reads or configured speech generation here. Fonts, generated audio, timing and correspondence are resolved and locked before rendering.
2. `video(props, prepared)` constructs a pure `Video` with target, rate, duration, fonts, background, a scene function, audio and checks.
3. The runner samples that function, resolves layout, renders and exports. Network calls never occur inside a scene function. Repeated or shuffled sample requests do not advance hidden state.

`FontSet::bundled()` is a pure embedded manifest for pinned regular, bold and monospace fonts. The runner loads its resources during preparation. It does not consult an implicit system-font list.

`prepare_code_morph!` resolves the referenced font resources under `AssetRead` before deterministic shaping and correspondence preparation. Shaping operates on locked font inputs; it must not consult an undeclared system-font registry. A function that only returns the bundled manifest does not itself read font files, so the narration-only examples need `Speech` without `AssetRead`.

Prepared results are associated with their input props and configuration. Changing narrated text or morph sources requires the corresponding preparation again; changing only an output target can reuse compatible assets. The runner records those dependencies rather than pairing new props with stale prepared content.

### Core values, time and delivery

| Surface | Canonical meaning |
|---|---|
| `Frame` | Explicit local sample time and duration/rate metadata; delivery index is distinct from mapped time. |
| `Node` | Immutable current-sample visual description, including layout, source metadata, identity and ordered image operations. It does not remember the arbitrary function that created it. |
| `Clip::from_view(duration, view)` | A bounded pure frame source, constructed once when assembling a video. Needed for sequencing and operations that request other times. |
| `Video::new(target, rate, duration, background, fonts)` | Output configuration plus `.scene(view)`, `.audio(track)`, `.markers(...)`, `.color(...)` and `.verify(...)`. |
| `Time`, `ms`, `sec`, `Rate::new` | Rational time and frame rate. `Time.max` and `.ceil_to_frame(rate)` support content-derived durations. |
| `Target` | Output dimensions and safe-area data. Landscape is 1920×1080; portrait is 1080×1920; square is 1080×1080. |

`f.time()` supplies the explicitly mapped local time. `f.progress(start,end,ease=...)` clamps to zero/one outside a validated increasing interval. The examples use `.Linear`, `.EaseOut`, `.EaseInOut` and `Ease::bezier(x1,y1,x2,y2)`. `f.last_sample_time()` is meaningful on a declared uniform local grid; it must not silently reconstruct mapped time from delivery index.

Editorial intervals are half-open. An animation ending at the exclusive video duration need not reach one on its last visible sample; finish earlier and hold, or target the uniform grid's last sample. Export rounds the frame count up and pads the final audio remainder; the report distinguishes declared duration from quantized delivery duration. `.ceil_to_frame` makes that rounding explicit in the content duration.

Geometry, font sizes, effect radii and offsets use pixels. Existing 2D rotation modifiers use radians. Progress and normalized strengths are dimensionless. `hex` supports RGB and RGBA forms; the last pair is alpha. Working color/alpha rules are explicit, with one final output transform. `ColorPipeline::linear_working_to_sdr()` selects the social example's output policy.

### Layout, semantics and image operations

`rect`, `circle`, `text`, `number` and the chart/code constructors provide content. `row` and `column` lay out children using `gap` and alignment. `stack` is an alignment/layout container; `canvas(width,height,children)` preserves child coordinates and draw order. `.pad`, `.background`, `.center_in`, `.translate`, `.scale`, `.opacity` and `.id` compose normally. Paint transforms do not reflow siblings. `Target.inset`, `.safe_social()` and `.safe()` supply versioned layout rectangles, not a guarantee about every platform's overlays.

`text(...)` may infer a refined `TextNode`, implicitly convertible to `Node`. Text-specific operations such as `reveal_words` and `style_words` act before image treatments and retain source/cluster mapping. `CodeMorphPlan.sample` similarly returns a code-capable value supporting `focus_source`. Applying `.fx` produces a general `Node`; subsequent semantic edits do not silently traverse back through that wrapper. Retain the original content value or edit the recipe's content stage.

`node.fx(effect)` consumes that node's combined image, isolating it when necessary. Effects and surrounding transforms apply in written order. Glowing a row differs from glowing its children; masking before glow differs from masking afterward. Radius is measured in the input scope's pixels: scaling a completed glow also scales its halo. Blurs, and kernels that declare a reach, expand paint bounds without changing layout size. Cache reuse must preserve these results.

`Title::neon` returns a finished general node. Its subsequent `.look(ink_reveal(...))` in the social example is an image operation, not a semantic word edit. Customized word motion belongs before the neon treatment, using ordinary public hd helpers or the editable recipe source.

### Clips and temporal effects

```hd
intro := Clip::from_view(duration=sec(3), view=fn(f): heading(f, props.label))
trail := intro.fx(Fx::echo(count=4, spacing=ms(80), decay=0.55, tail=.Include))
```

One effect catalogue has typed receiver requirements. Current-image effects such as glow accept nodes and can lift over clips; echo requires a clip. Four echo copies means four delayed samples in addition to the current image. Copy `k` samples `t−k×spacing` with weight `decay^k`; default source-over ordering is oldest to newest. Out-of-range inputs are transparent. Default tail policy preserves duration; `.Include` adds `count×spacing`. Repeated translucent edges need not equal the unprocessed source, so exact final holds require an explicit unprocessed hold or effect fade.

`Composition::series`, `parallel` and placement helpers return clips. They determine local source times before applying image transitions. `transition(a,b,effect,progress)` combines already sampled nodes; progress alone does not determine both source times. Retiming via `TimeMap` composes explicitly with echo and other temporal operations. Shutter sampling requests the whole selected input scope at subframe times. Audio is separate; visual retiming or echo never silently processes sound.

### Prepared content used by the examples

**Narration.** `voiceover!` accepts a configured voice and named `SpeechSegment` values. `VoiceTrack` exposes `.duration`, `.cue(id)` intervals, `.words` and `.audio()`. Missing cue IDs are preparation/preflight errors, not zero-time fallbacks. Generated bytes and alignment are locked. `captions(words,time,style,box)` uses actual word intervals, wraps inside its box and retains word/source correspondence. Caption styles `.explainer()` and `.social()` choose versioned typography; `.gain_db` changes audio gain without shifting timing.

**Code morphs.** `prepare_code_morph!` takes both source strings, language, fonts, style, width, matching policy and unmatched behavior. It prepares stable token correspondence and reserves the union of endpoint bounds. `.sample(progress)` has exact source endpoints; unmatched tokens fade. `.focus_source(.After,text="fold",amount,dim)` selects the prepared after-source range, with zero amount leaving appearance unchanged. Focus changes presentation, not layout.

**Charts and counters.** `Table::columns` combines equally sized text/numeric columns. `BarChart::new(... category,value,key)` uses unique stable category keys. `.domain`, `.size`, `.axis_titles`, `.value_labels`, `.color`, `.reveal` and `.node` produce the chart. Size includes axes, labels and reserved margins. Reveal changes presentation while preserving data/domain. `NumberFormat::integer` and `::fixed(...suffix)` control display; `number(...tabular=true)` requests equal-width digits.

**Looks used in the social example.** All preset versions, defaults and seeds enter render identity:

| API | Required contract |
|---|---|
| `Background::aurora(size,palette,time,seed)` | Opaque coverage of `size`; a direct seeded time function. |
| `Title::neon(text,size,max_width,max_lines,color)` | Pixel font size, pinned bold face, stable wrapping and bounded glow; exceeding line limits is diagnosed. |
| `ink_reveal(progress,seed)` | Zero is transparent; one is the exact source; reversible spatial mask with stable seed. |
| `light_sweep(progress,strength,width=0.16)` | One alpha-respecting sweep; endpoint identity; width is a fraction of source width. |
| `card_flip(progress,from)` | Invisible entrance at zero, exact front-facing source at one; stable layout box. |
| `film_finish(preset,seed)` | Contrast/vignette/grain, preserved alpha, no extra output transform; grain uses `floor(time×24 Hz)` from the frame. |
| `ParticleEffect::sparks(time,birth,emit_for,life,seed,amount,origin,color)` | Analytic seeded particles; `.Subtle` specifies 96 sparks. Each exists only for `0≤age<life`; all are gone by `birth+emit_for+life`. |

`glow(radius,strength,color?)` adds a bounded halo; omitted color follows source color. `shadow(offset,radius,color)` places a shadow behind its source. Like every look above, they are `Look`s from `pkg.looks`, applied with `node.look(...)`: hd functions over the core operations below, not core features.

### Core image operations and the kernel interface

The core has five image operations. Everything else is built from them, in `pkg.looks` (bundled) or in a project:

| Operation | What it does |
|---|---|
| `node.fx(Fx::blur(radius))` | Separable gaussian over the node's isolated pixels; grows the scope by 1.5 radii. |
| `node.fx(Fx::kernel(wgsl, params, reach))` | A user WGSL pixel kernel over the isolated pixels. |
| `node.blend(mode)` | The node as one layer, combined with what's under it (multiply, screen, overlay, add, ...). |
| `node.mask(.Alpha(shape, invert))`, `node.reveal(Reveal::wipe(...))` | Alpha masks; no offscreen pass. |
| isolation | Implied by `.fx`: effects written in a row share one scope, drawn once, then each pass in order. |

A kernel's WGSL defines `fn kernel(p: vec2<f32>) -> vec4<f32>`: the premultiplied color at pixel center `p` of the scope. It may call `source(p)` (the scope's pixels, premultiplied, bilinear, transparent outside), `param(i)` (up to 16 floats from hd) and `unit(p)` (`p` in the scope's own units). It may read `SIZE` (pixels), `SCALE` (pixels per unit) and `REGION` (the scope in units). Names starting with `nippo` are reserved. The renderer compiles each distinct kernel once. A compile error stops the render with the WGSL compiler's message verbatim, so the agent that wrote it can fix it. This interface is versioned: changing it is a breaking change to every project's looks.

A `Look` is `fn(Node) -> Node`. A look that needs two copies of its source (glow, shadow) draws the source twice; identical scopes within a frame share one result (#10), so that costs only the vector drawing.

### Contracts for the four complete examples

| Example | Inputs and intended behavior |
|---|---|
| Explainer | Configured narrator; three named cues; fixed diagram slots; cache-hit request/return motion; captions and a final hold. |
| Code walkthrough | Embedded before/after hd; prepared token morph from 3–5 seconds; after-source focus from 6–7 seconds; stable panel bounds. |
| Data story | Synthetic five-day values, validated range and positive baseline; final value cannot exceed baseline for the “fewer” wording; responsive landscape/portrait/square layout. |
| Social promo | Headline/tagline drive narration; aurora/neon/ink/sweep, cue-driven flip/sparks, film finish before captions; duration includes the last possible spark and a hold. No model or image asset is required. |

`Check` values declare expectations, not passed results. The examples request missing-glyph, text/safe-area, caption coverage, asset-failure, morph-endpoint/unique-match, stable-layout, chart-label/domain and shuffled-sampling checks. `Check::no_overlap(a,b)` checks the nontransparent, transformed paint bounds of the named components at inspected times and reports possible overlap; it is conservative rather than a pixel-perfect occlusion proof. This keeps a long social tagline from silently expanding its card into captions: the runner rejects a failed check and reports the responsible props/layout. Retain IDs, source locations and sampled-time coverage. Structural morph checks do not establish that ambiguous matches look good. Actual layout, typography and motion require rendered review. Pure callbacks may expose only sampled diagnostics; no whole-program duration inference is promised. Cross-device pixel equality is not guaranteed; shuffled-frame checks use declared same-backend tolerances.

The explainer duration covers both the final narrated word and the final cue-driven motion, followed by a hold and one frame-grid rounding. The code progress bar targets the last visible uniform sample rather than the exclusive end. The social example has no model; it includes a conservative card/caption overlap check. These are intended contracts, not render-verified outcomes.

## 8. Architecture and rendering pipeline

### Ownership: hd decides the video; native executes primitives

| Capability | Native responsibility | Responsibility retained in hd |
|---|---|---|
| `Shaper` | Font parsing, shaping and glyph/source-cluster data | Font selection, fallback policy, line breaking, layout, text selection and morph correspondence |
| `Gpu`, evolving `Canvas` | Device/queue, opaque resources, uploads, Vello drawing, supplied render/compute pipelines, readback and completion | Effect recipes, shaders as library assets, pass ordering, bounds, masks, color policy, resource reuse and cache policy |
| `Media` | Probe/demux, seek/flush/decode mechanics, PCM extraction, surface import/transfer and codec state | Clip time maps, requested timestamps, frame-selection policy, look-ahead, proxies and audio analysis |
| `Output`, evolving `Encoder` | Encode/mux, bounded submissions, draining and granted file/stream sinks | Export profiles, audio mix/filter plans, timestamps, delivery policy and reporting |

These are practical capability groupings, not a mandate for four exact Rust traits. Native must own in-flight resource lifetimes, safe handles, device affinity, memory validation and codec state. Those duties do not give it ownership of components, animation, layout, particles or a hidden timeline. An upload must consume/copy a Wasm buffer safely or use an explicit stable-allocation contract; queued GPU work cannot retain an unprotected pointer into movable guest memory.

Batch operations across the host boundary. One frame may require several ordered submissions, but a particle effect must not make a host call per particle. Keep dense image processing on the GPU, through blurs and WGSL kernels that hd hands to native: bundled in `pkg.looks` or written by the project. Native compiles and runs kernels; it never decides which effect a frame gets.

The hd evaluator discovers work through explicit source/effect requests produced by sampled nodes. It can preserve semantic text, code tokens, keyed chart marks and source geometry while creating isolated images where processing requires them. Grouping, image isolation and caching are separate decisions. Compatible transforms can be concatenated; an effect or mask that changes their meaning prevents that optimization. Professional precedents include FxPlug's separate bounds/input-region/render contracts and Nuke's transform concatenation. [FxPlug rendering](https://developer.apple.com/documentation/professional-video-applications/rendering-in-fxplug.md); [Nuke concatenation](https://learn.foundry.com/nuke/current/content/comp_environment/transforming_elements/node_concatenation.html).

### Keep the Vello boundary explicit

Use one host-owned GPU context for Vello and subsequent effects. The inspected `canvas.rs` creates its device internally and creates an output with `STORAGE_BINDING | COPY_SRC`, so sampling that output requires a compatible additional usage or a deliberate GPU copy. [Pinned canvas implementation](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/native/provider/src/canvas.rs).

Vello 0.12's real `Renderer::render_to_texture` takes a device, queue, scene and texture view; its documented target is `Rgba8Unorm` with `STORAGE_BINDING`. It does not accept an arbitrary FP16 render target. `register_texture` uses the image-atlas path, requires RGBA8/`COPY_SRC` and assumes straight alpha; it is not a general zero-copy bridge for processed images. Changed overrides require `mark_override_image_dirty`. Queue ordering is feasible, but the public API does not promise embedding every Vello draw and custom pass in one caller-owned command buffer. [Vello Renderer API](https://docs.rs/vello/0.12.0/vello/struct.Renderer.html).

Therefore, tag and convert the vector output deliberately before downstream processing. FP16 intermediates can improve subsequent glow accumulation; they cannot restore precision or range already lost upstream. Establish the selected path's transfer/alpha behavior with small color-ramp and blend fixtures: `Unorm` alone does not specify image meaning. Preserve the fast vector-only route for scenes that do not need extra passes.

### Preparation, footage and sound

Preparation resolves assets, font manifests, media metadata, speech duration, caption alignment, morph correspondence and expensive static layouts before rendering. Store content hashes and relevant tool/model/settings versions alongside the actual generated bytes. Reproducibility depends on retained results; a prompt and seed do not guarantee that a service will regenerate identical media later. Network requests remain outside frame evaluation.

A prepared `VideoAsset` should record its stream identity, exact time base, presentation timestamps, available source interval, orientation, pixel aspect ratio and color/alpha interpretation. The pure component requests an image at source time. Native performs the stateful packet, seek, reference-frame and reorder work. Real underlying APIs include `avformat_seek_file`, `avcodec_send_packet` and `avcodec_receive_frame`; `AVFrame` carries presentation and color metadata. [FFmpeg demux APIs](https://www.ffmpeg.org/doxygen/trunk/group__lavf__decoding.html); [send/receive contract](https://ffmpeg.org/doxygen/trunk/group__lavc__encdec.html); [AVFrame](https://www.ffmpeg.org/doxygen/trunk/structAVFrame.html).

For variable-frame-rate footage, select by presentation interval, not `seconds × nominal_fps`. Seek to an appropriate earlier decode point, then decode through to the required presentation time. Reverse playback should use bounded decoded windows or prepared proxies. A random-access public interface must not imply constant-time seeks. Cache decoded surfaces by asset, stream, timestamp and conversion format, with explicit memory limits.

Support three honestly reported paths: software decode plus upload; hardware decode plus compatible GPU import; and hardware decode plus transfer/upload. FFmpeg distinguishes `av_hwframe_map` from `av_hwframe_transfer_data`; neither establishes universal zero-copy interoperability with wgpu. The native boundary reports format, device, transfer and lifetime requirements, while hd selects policy. Software codecs remain compatible with mandatory GPU rasterization. [FFmpeg hardware-frame APIs](https://www.ffmpeg.org/doxygen/trunk/hwcontext_8h.html).

Audio remains a separate timed signal. Footage convenience functions can pair picture/audio trims and retiming under a documented pitch policy. A visual echo never implicitly echoes sound. Keep mix decisions in hd, including generation of the existing FFmpeg filter graph. Prepare waveform min/max pyramids, RMS envelopes, spectrum windows and onset/beat estimates once; record window/hop/sample-rate conventions and expose confidence or manual overrides. Rendering samples these immutable arrays.

TTS, transcription and forced alignment are preparation adapters returning retained audio and timing data. Provider alignment may require conversion to word intervals; preserve the source mapping. ElevenLabs' real `convert-with-timestamps` endpoint is one such adapter input, not a native framework dependency. Screen-recording zoom can similarly use a prepared pointer/click sidecar or an authored focus curve, with maximum zoom and caption-safe framing. [Timed speech API](https://elevenlabs.io/docs/api-reference/text-to-speech/convert-with-timestamps); [Screen Studio auto zoom](https://screen.studio/guide/auto-zoom).

### Sampling, caches and parallel work

Cache preparation separately from frame results: fonts/shaping, endpoint layouts, parsed assets, geometry and reusable draw commands have different lifetimes from decoded surfaces or processed images. A cached image must match content, captured immutable inputs, local sample time, viewport/resolution, quality, effect/kernel version and color/alpha contract. Include every upstream dependency, including an explicit glass backdrop or the additional times requested by echo. An unchanged node ID does not establish unchanged pixels.

Source identity must survive repeated samples. Construct retained clips during video construction, or use explicit stable source identities; a new closure allocation is not automatically a cache key. Arbitrary pure callbacks remain valid and may rebuild nodes each sample. The implementation must not promise static dependency extraction from arbitrary hd code. Cache what can be proven equivalent and evaluate the rest conservatively.

Retiming maps a component's local time to its upstream source time. Cache keys must reflect that mapping and source duration metadata. A frozen source can be reused while downstream grain still changes. Temporal effects request declared neighboring samples, including signed shutter offsets; they do not consume whichever frame happened to render last. A blur samples its complete input scope, so an animated transform contributes only when inside that scope. Group opacity, mask/glow order and semantic editing must remain unchanged by optimization.

Use a bounded pool of independent Wasmtime stores/instances for parallel frame building, sharing compiled modules and immutable host assets where appropriate. Do not concurrently enter one mutable store. Wasmtime's multithreaded embedding example uses shared engine/module state with separate stores. Coordinate one GPU queue and bounded in-flight resources first; additional CPU workers help only while building frames is limiting. Decoder request ordering and output presentation ordering remain explicit. [Wasmtime multithreaded embedding](https://docs.wasmtime.dev/examples-multithreaded-embedding.html).

Distributed rendering comes after local measurement. Lock project/assets, output range, seeds, quality and backend versions. Assign contiguous frame ranges to reduce seeks, include temporal dependencies, and discard duplicated boundary outputs. Stateful simulations require prepared bakes or defined checkpoints. Compressed chunks need compatible encoding and timestamp/mux handling; byte concatenation is not a general assembly method. Mix and normalize audio once. Promise stable semantic requests and tested pixel tolerances, not universal byte identity across GPUs or hardware encoders.

### Color, alpha, codecs and loudness

Make transfer function, primaries, range, alpha convention and bit depth part of surface metadata. Use an explicitly defined working space and premultiplied compositing, with deliberate conversions at straight-alpha/file boundaries. Specify the working domain for artistic blend modes. Begin with a validated SDR path; end-to-end HDR needs an audited vector boundary, luminance convention, gamut/tone mapping, PQ/HLG conversion and delivery metadata. Neither a floating-point intermediate nor a ten-bit codec option is sufficient.

Named export profiles should expose their resolved settings and validate codec, container and pixel format together. Keep H.264/x264 as the controlled baseline, then offer HEVC/AV1 where the selected build supports them. Alpha profiles can wrap real options such as `prores_ks -profile:v 4444 -pix_fmt yuva444p10le -alpha_bits 16` and `libvpx-vp9 -pix_fmt yuva420p`. FFmpeg documents ProRes 4444/4444XQ and alpha-bit choices; its libvpx encoder implements alpha formats. Probe the installed build and verify transparent output after decoding in intended consumers. [FFmpeg codec options](https://ffmpeg.org/ffmpeg-codecs.html#ProRes); [libvpx encoder source](https://www.ffmpeg.org/doxygen/trunk/libvpxenc_8c_source.html).

Keep effects on the GPU and permit one bounded final readback when required. Raw RGBA sent through FFmpeg stdin is not zero-copy. A hardware encoder using compatible surfaces is a separate measured path with its own quality, format and lifetime constraints. `Output` should accept a granted file or stream sink so finishing a movie does not require returning the entire file through Wasm memory.

Normalize the final audio mix when a delivery profile requests measured integrated loudness and a true-peak ceiling. FFmpeg's `loudnorm` supports measurement and a second pass using `measured_I`, `measured_LRA`, `measured_TP` and `measured_thresh`; linear mode can fall back to dynamic when constraints cannot be satisfied. Set output sample rate explicitly. Targets are configurable delivery choices, not one universal social-video standard. [FFmpeg loudnorm](https://ffmpeg.org/ffmpeg-filters.html#loudnorm).

### Preserve the measured baseline; fix visible costs first

The user's approximately 350 fps at 1080p with x264 veryfast on an M3 Max is the baseline to reproduce. The reported competitor ratios and encoding bottleneck were not independently measured in this research. A faster raster stage may leave total export unchanged when encoding remains limiting; richer effects can shift that balance.

The inspected code already has double-buffered readback, a bounded encoder writer and exact consecutive-display-list reuse. Source-visible opportunities are narrower: raw pixels are copied from padded mapped rows and then copied into an encoder vector; a shared mutex can remain held during a blocking queue send; finalization reads the whole completed movie into native memory, returns bytes to hd, then writes them again. Test ownership transfer, session-local locking and direct output sinks before adding broad concurrency. These are observed code paths, not measured percentages of runtime. [Canvas](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/native/provider/src/canvas.rs); [encoder](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/native/provider/src/encoder.rs); [hd render loop](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/src/render/mod.hd).

Measure preparation, hd evaluation/layout, GPU passes, readback, encoding, finalization, worst-frame latency and peak memory separately, alongside complete export. A proposed simple-scene gate is at most 5% warm render-only median regression. Compare current accelerated Remotion at matched content, resolution, output quality and hardware; separate software from hardware codec results. Test both the original scene and eight representative finished videos. Authoring success should include compilation retries, revision success, visual defects and time to accepted output.

## 9. Roadmap, risks and open questions

Estimates are **engineer-weeks**, including implementation, documentation, effect design and validation. They assume the existing hd/Vello base, one supported desktop GPU/backend initially, and three experienced engineers covering hd/runtime, GPU effects and media/authoring. They are planning ranges, not measured velocity.

| Milestone | Exit condition | Effort |
|---|---|---|
| **1. Most explainer videos need nothing else** | Prepared fonts/assets; local/rational time and cues; narration/word captions; code/text morphs; basic charts, diagrams, math and SVG; footage/audio analysis; aspect variants; agent-readable checks/stills/sheets/inspection. A coherent library includes masks, glow/sweep, organic reveals, titles/lower thirds, backgrounds, sparks/confetti, a bounded card flip and clean film finish. All four complete example classes render. | **32–48**, roughly **14–20 calendar weeks** |
| **2. Professional motion library** | Eight polished showcase clips and roughly 20–30 recipes built from reusable operations: glass/prism, liquid/film-burn/whip/curl, particle assembly, replication, trails/echoes, selective motion blur and audio-reactive/film treatments. Publish quality/cost profiles. | **14–24**, roughly **6–11 calendar weeks** |
| **3. Production throughput and delivery** | Profile-driven concurrency, bounded caches/media batching, hardware-codec evaluation, tested alpha/loudness/color profiles and resumable jobs. Immediate copy/lock/sink fixes land earlier. | **12–20** |
| **Optional specialist shot packs** | Requested product turntables/extruded titles with bounded framing/material support; separately justified analysis or simulation effects. | **8–16** for a limited shot pack; advanced families estimated separately |

Begin milestone 1 with a **4–6 engineer-week integration gate included in its total**: reuse a title function with different props/local times, animate words, prepare particles from its fill, retime/echo its clip, compare mask/glow ordering, and keep captions outside finishing effects. Render samples in shuffled order. This proves the composition model while producing attractive examples, before expanding the catalogue. Refine the estimates from that result.

### Risks and open questions

Polish consumes real effort: readable holds, multilingual shaping, short-duration behavior, edge treatment, aspect variants and useful defaults matter as much as adding an operator. Temporal effects multiply sample requests and memory pressure; publish bounded quality levels and diagnose excessive work. GPU comparisons need declared tolerances, while prepared assets and semantic timing can have stronger identity guarantees.

Prototype the remaining decisions: subframe behavior of legacy index-based functions; persistent callback identity and captured-props hashing; semantic capabilities after image processing; memory budgets and cache eviction; decoder-surface interoperability on the first platform; and the selected color/alpha boundary. Keep ordinary callbacks legal when an optimization cannot prove their dependencies.

Deliberately exclude a visual editor/timeline, browser fidelity, external editor-project interchange, native scene/ECS ownership, public GPU programming, broad 3D modeling/physics, arbitrary feedback without replay semantics, and a CPU raster fallback. Ordinary media import/export remains necessary. Adopt professional effects' useful semantics and develop original recipes; binary-plugin compatibility, copied preset assets and pixel matching are not deliverables.

## 10. Four complete example videos

Type-checked versions of these four live in `src/examples/` and follow the changes listed in §7. The listings below are the original proposals. These are complete project specifications against the proposed `nippo.vnext` prelude. They include project props, preparation, helper functions and video construction. They have not been compiled or rendered against the current Nippo checkout. Standard-library operations and font manifests are specified in section 7; the native/framework capabilities are specified in section 8.

The explainer and social promo require a configured `narrator` or a recorded fake speech fixture. No external provider was called in this research. The code walkthrough embeds its source strings. The data story uses explicitly synthetic data and renders three authored aspect variants. Verification declarations are intended checks, not claims that rendering passed.

### 10.1 Narrated explainer

A cache explanation with prepared narration cues, diagram motion, timed captions and an explicitly reserved final hold.

```hd
## Proposed nippo.vnext API; design example, not current executable Nippo.
use nippo.vnext.prelude

pub struct Props:
    title: string = "Why a cache helps"

pub struct Prepared:
    voice: VoiceTrack
    fonts: FontSet

pub fn prepare!(p: Props) -> Result[Prepared, PrepareError] $ Speech:
    voice := voiceover!(
        voice=Voice::configured("narrator"),
        segments=[
            SpeechSegment { id: "ask", text: "A request arrives. Without a cache, we repeat the same expensive work." },
            SpeechSegment { id: "store", text: "A cache stores the result under a stable key." },
            SpeechSegment { id: "reuse", text: "The next request reuses that result. Less work, with the same answer." },
        ],
    )?
    .Ok(Prepared { voice: voice, fonts: FontSet::bundled() })

fn card(label: string, tint: Color) -> Node:
    canvas(280.0, 120.0, [
        rect(0.0, 0.0, 280.0, 120.0, tint, radius=24.0),
        text(label, size=44.0, weight=700.0, color=Color::white()).center_in(280.0, 120.0),
    ])

fn scene(f: Frame, p: Props, a: Prepared, target: Target) -> Node:
    store := a.voice.cue("store").start
    reuse := a.voice.cue("reuse").start
    appear := f.progress(store, store + ms(500), ease=.EaseOut)
    hit := f.progress(reuse, reuse + ms(800), ease=.EaseInOut)
    travel := f.progress(ms(200), ms(1400), ease=.EaseInOut)
    hit_in := f.progress(reuse, reuse + ms(600), ease=.EaseInOut)
    hit_out := f.progress(reuse + ms(700), reuse + ms(1300), ease=.EaseInOut)
    hit_visible := if f.time() >= reuse && f.time() < reuse + ms(650): 1.0 else: 0.0
    answer_visible := if f.time() >= reuse + ms(700) && f.time() < reuse + ms(1450): 1.0 else: 0.0
    diagram := canvas(1320.0, 320.0, [
        card("Request", hex("#334155")).id("request"),
        card("Cache", hex("#0e7490")).id("cache").opacity(appear).translate(520.0, 0.0),
        card("Compute", hex("#4338ca")).id("compute").opacity(1.0 - 0.65 * hit).translate(1040.0, 0.0),
        text("→", size=64.0, color=hex("#67e8f9")).translate(370.0, 25.0),
        text("→", size=64.0, color=hex("#67e8f9")).translate(890.0, 25.0).opacity(1.0 - hit),
        circle(140.0 + 1040.0 * travel, 160.0, 12.0, hex("#fbbf24"))
            .opacity(1.0 - appear).id("miss-packet"),
        circle(140.0 + 520.0 * hit_in, 190.0, 12.0, hex("#a5f3fc"))
            .opacity(hit_visible).id("hit-packet"),
        circle(660.0 - 520.0 * hit_out, 240.0, 12.0, hex("#86efac"))
            .opacity(answer_visible).id("cached-answer"),
        text("Cache hit → same answer", size=32.0, color=hex("#86efac"))
            .translate(440.0, 270.0).opacity(hit_out),
    ])
    return canvas(target.width, target.height, [
        column([
            text(p.title, size=76.0, weight=700.0, color=Color::white(), max_width=1720.0),
            diagram,
            text("Stable key → reusable result", size=38.0, color=hex("#a5f3fc"))
                .opacity(hit).look(glow(radius=10.0, strength=0.3)),
        ], gap=72.0, align=.Center).center_in(target.width, target.height - 180.0),
        captions(a.voice.words, time=f.time(), style=CaptionStyle::explainer(),
            box=Rect { x: 160.0, y: 875.0, width: 1600.0, height: 150.0 }).id("captions"),
    ])

pub fn video(p: Props, a: Prepared) -> Video:
    target := Target::landscape_1080p()
    rate := Rate::new(30, 1)
    final_motion := a.voice.cue("reuse").start + ms(1450)
    duration := (a.voice.duration + ms(700)).max(final_motion + ms(700)).ceil_to_frame(rate)
    Video::new(target=target, rate=rate, duration=duration,
        background=hex("#0b1020"), fonts=a.fonts)
        .scene(fn(f): scene(f, p, a, target))
        .audio(a.voice.audio().gain_db(-1.0))
        .verify([Check::no_missing_glyphs(), Check::text_inside_canvas(),
            Check::captions_cover_speech(), Check::no_silent_asset_failures()])
```

### 10.2 Code walkthrough with diff morphs

Prepared token correspondence preserves continuity between two code versions; the final source receives focused emphasis.

```hd
## Proposed nippo.vnext API; all displayed code and timings are supplied here.
use nippo.vnext.prelude

BEFORE := "fn total(items: List[f64]) -> f64:\n    let mut sum = 0.0\n    for item in items:\n        sum += item\n    sum"
AFTER := "fn total(items: List[f64]) -> f64:\n    items.iter().fold(0.0, fn(sum, item): sum + item)"

pub struct Props:
    title: string = "Keep the intent; remove the loop"

pub struct Prepared:
    morph: CodeMorphPlan
    fonts: FontSet

pub fn prepare!(p: Props) -> Result[Prepared, PrepareError] $ AssetRead:
    fonts := FontSet::bundled()
    morph := prepare_code_morph!(BEFORE, AFTER, language="hd", fonts=fonts,
        style=CodeStyle::dark(size=34.0), width=1600.0,
        matching=CodeMatching::tokens_with_context(), unmatched=.Fade)?
    .Ok(Prepared { morph: morph, fonts: fonts })

fn scene(f: Frame, p: Props, a: Prepared) -> Node:
    progress := f.progress(sec(3), sec(5), ease=Ease::bezier(0.3, 0.0, 0.2, 1.0))
    focus := f.progress(sec(6), sec(7), ease=.EaseOut)
    panel := a.morph.sample(progress)
        .focus_source(.After, text="fold", amount=focus, dim=0.35)
        .pad(40.0).background(hex("#101a2d"), radius=28.0)
        .id("code").look(shadow(offset=Point { x: 0.0, y: 14.0 }, radius=30.0,
            color=hex("#00000080")))
    label := if f.time() < sec(5): "Explicit iteration" else: "A single reduction"
    canvas(1920.0, 1080.0, [
        column([
            text(p.title, size=66.0, weight=700.0, color=Color::white()),
            panel,
            text(label, size=38.0, color=hex("#a5b4fc")).id("explanation"),
            text("Token identity carries the reader through the change.", size=32.0,
                color=hex("#94a3b8")).opacity(focus),
        ], gap=42.0, align=.Center).center_in(1920.0, 1080.0),
        rect(0.0, 1068.0, 1920.0 * f.progress(sec(0), f.last_sample_time()), 12.0,
            hex("#22d3ee")).id("progress"),
    ])

pub fn video(p: Props, a: Prepared) -> Video:
    Video::new(target=Target::landscape_1080p(), rate=Rate::new(30, 1), duration=sec(10),
        background=hex("#070b15"), fonts=a.fonts)
        .scene(fn(f): scene(f, p, a))
        .markers([Marker { id: "before", time: sec(1) },
            Marker { id: "morph", time: sec(4) }, Marker { id: "after", time: sec(7) }])
        .verify([Check::no_missing_glyphs(), Check::text_inside_canvas(),
            Check::morph_endpoints_equal_sources(a.morph), Check::unique_morph_matches(a.morph),
            Check::stable_layout("code")])
```

### 10.3 Data story with charts and aspect variants

A validated synthetic dataset drives a chart and numerical summary in landscape, portrait and square arrangements.

```hd
## Proposed nippo.vnext API. Values are synthetic tutorial data, not benchmarks.
use nippo.vnext.prelude

pub struct Props:
    title: string = "A week of fewer repeated jobs"
    daily_jobs: List[f64] = [120.0, 108.0, 89.0, 76.0, 63.0]

pub struct Prepared:
    table: Table
    fonts: FontSet

pub fn prepare!(p: Props) -> Result[Prepared, PrepareError]:
    validate!(p.daily_jobs.len() == 5, "daily_jobs must contain five values")?
    validate!(p.daily_jobs.iter().all(fn(v): v >= 0.0 && v <= 140.0),
        "daily_jobs must lie within the declared chart domain 0..140")?
    validate!(p.daily_jobs[0] > 0.0 && p.daily_jobs[4] <= p.daily_jobs[0],
        "This reduction template requires a positive baseline and a final value no larger than it")?
    table := Table::columns([
        Column::text("day", ["Mon", "Tue", "Wed", "Thu", "Fri"]),
        Column::numbers("jobs", p.daily_jobs),
    ])
    .Ok(Prepared { table: table, fonts: FontSet::bundled() })

fn scene(f: Frame, p: Props, a: Prepared, target: Target) -> Node:
    portrait := target.height > target.width
    safe := target.safe()
    chart_width := safe.width
    chart_height := if portrait: 760.0 else: 480.0
    reveal := f.progress(ms(800), sec(3), ease=.EaseOut)
    last := p.daily_jobs[4]
    first := p.daily_jobs[0]
    reduction := if first > 0.0: 100.0 * (first - last) / first else: 0.0
    metric := reduction * f.progress(sec(4), sec(6), ease=.EaseOut)
    plot := BarChart::new(a.table, category="day", value="jobs", key="day")
        .domain(0.0, 140.0).size(chart_width, chart_height)
        .axis_titles(x="Weekday", y="Repeated jobs")
        .value_labels(NumberFormat::integer())
        .color(hex("#22d3ee")).reveal(reveal).node().id("chart")
    column([
        text(p.title, size=if portrait: 62.0 else: 70.0, weight=700.0,
            color=Color::white(), max_width=chart_width),
        plot,
        number(metric, format=NumberFormat::fixed(1, suffix="% fewer"),
            size=72.0, tabular=true, color=hex("#86efac")).id("metric"),
        text("Synthetic example data • identical task definition each day", size=28.0,
            max_width=chart_width, color=hex("#94a3b8")),
    ], gap=36.0, align=.Center).center_in(safe.width, safe.height).translate(safe.x, safe.y)

pub fn video(p: Props, a: Prepared, target: Target) -> Video:
    Video::new(target=target, rate=Rate::new(30, 1), duration=sec(9),
        background=hex("#07151c"), fonts=a.fonts)
        .scene(fn(f): scene(f, p, a, target))
        .verify([Check::text_inside_safe_area(), Check::chart_labels_do_not_overlap("chart"),
            Check::chart_domain_contains_data("chart"), Check::no_missing_glyphs()])

pub fn variants(p: Props, a: Prepared) -> List[Video]:
    [video(p, a, Target::landscape_1080p().inset(100.0)),
     video(p, a, Target::portrait_1080p().safe_social()),
     video(p, a, Target::square_1080p().inset(80.0))]
```

### 10.4 Portrait social clip with polished effects

A 9:16 composition combines an aurora background, neon/ink title, sweep, card flip, finite sparks, a film finish and sharp captions. It requires no GPU or 3D programming.

```hd
## Proposed nippo.vnext API: a 9:16 promo built from video effects.
## This is a design example, not implemented or render-verified code.
use nippo.vnext.prelude

SPARK_DELAY := ms(350)
SPARK_EMISSION := ms(350)
SPARK_LIFE := ms(1600)

pub struct Props:
    headline: string = "Your next idea. In motion."
    tagline: string = "Create. Animate. Render."

pub struct Prepared:
    voice: VoiceTrack
    fonts: FontSet

pub fn prepare!(p: Props) -> Result[Prepared, PrepareError] $ Speech:
    voice := voiceover!(voice=Voice::configured("narrator"), segments=[
        SpeechSegment { id: "hook", text: p.headline },
        SpeechSegment { id: "promise", text: p.tagline },
    ])?
    .Ok(Prepared { voice: voice, fonts: FontSet::bundled() })

fn scene(f: Frame, p: Props, a: Prepared) -> Node:
    launch := a.voice.cue("promise").start
    intro := f.progress(ms(100), ms(900), ease=.EaseOut)
    sweep := f.progress(ms(1000), ms(1800), ease=.EaseInOut)
    card_in := f.progress(launch, launch + ms(650), ease=.EaseOut)
    background := Background::aurora(size=Size { width: 1080.0, height: 1920.0 },
        palette=.MidnightCyan, time=f.time(), seed=7)
    title := Title::neon(p.headline, size=92.0, max_width=880.0, max_lines=3,
        color=hex("#a5f3fc"))
        .look(ink_reveal(progress=intro, seed=11))
        .look(light_sweep(progress=sweep, strength=0.25))
        .translate(100.0, 330.0).id("headline")
    card := column([
        text("YOUR NEXT CHAPTER", size=24.0, weight=700.0, color=hex("#67e8f9")),
        text(p.tagline, size=54.0, weight=700.0, max_width=736.0, color=Color::white()),
        text("Made with code. Ready for video.", size=28.0,
            max_width=736.0, color=hex("#cbd5e1")),
    ], gap=24.0).pad(52.0).background(hex("#111b38"), radius=36.0)
        .center_in(880.0, 400.0)
        .look(card_flip(progress=card_in, from=.Left))
        .translate(100.0, 1000.0).id("promise-card")
    sparks := ParticleEffect::sparks(time=f.time(), birth=launch + SPARK_DELAY,
        emit_for=SPARK_EMISSION, life=SPARK_LIFE, seed=42, amount=.Subtle,
        origin=Point { x: 540.0, y: 1220.0 }, color=hex("#67e8f9"))
        .id("sparks")
    art := canvas(1080.0, 1920.0, [
        background,
        text("NIPPO / IDEAS IN MOTION", size=26.0, weight=700.0,
            color=hex("#a5b4fc")).translate(100.0, 190.0),
        sparks, title, card,
    ]).look(film_finish(preset=.CleanCinematic, seed=19))
    canvas(1080.0, 1920.0, [
        art,
        captions(a.voice.words, time=f.time(), style=CaptionStyle::social(),
            box=Rect { x: 110.0, y: 1550.0, width: 760.0, height: 140.0 })
            .id("captions"),
    ])

pub fn video(p: Props, a: Prepared) -> Video:
    rate := Rate::new(30, 1)
    last_spark := a.voice.cue("promise").start + SPARK_DELAY + SPARK_EMISSION + SPARK_LIFE
    duration := (a.voice.duration + ms(700)).max(last_spark + ms(500)).ceil_to_frame(rate)
    Video::new(target=Target::portrait_1080p().safe_social(), rate=rate,
        duration=duration, background=hex("#05091c"), fonts=a.fonts)
        .scene(fn(f): scene(f, p, a))
        .audio(a.voice.audio())
        .color(ColorPipeline::linear_working_to_sdr())
        .verify([Check::no_missing_glyphs(), Check::text_inside_canvas(),
            Check::captions_inside_safe_area(),
            Check::no_overlap("promise-card", "captions"),
            Check::same_result_for_shuffled_frames()])
```

## Appendix A. Ten ideas worth stealing

The external snippets below use real documented APIs or explicitly labeled vendor controls. Proposed Nippo equivalents are design recommendations.

### 1. Ordinary parameterized components

Remotion explicitly motivates React through reuse, parameterization and nesting. Its documented invocation is `<Title color="#0b84f3">Hello</Title>`. Nippo's equivalent is an ordinary hd function with typed arguments, returning semantic `Node` content; an animated function also receives its local `Frame`. **AI value:** one small, learnable model covers titles, charts and reusable scenes. Familiarity with React is unnecessary. [Remotion composition guide](https://www.remotion.dev/docs/composing).

### 2. Editable recipes behind finished looks

Sapphire combines several effects in S_Effect and exposes selected internal controls. **Vendor controls:** `S_Effect: Source, Mask, Background; Load Preset`. Adopt named, typed hd recipes whose implementation uses the same public operations as custom videos. Keep their parts reusable and defaults versioned. **AI value:** an agent starts with a polished result, then changes its selector, timing or appearance without rebuilding everything or accepting an opaque preset. [S_Effect](https://borisfx.com/documentation/sapphire/ae/effect/), [published controls](https://borisfx.com/documentation/sapphire/ae/general-info/).

### 3. Meaningful cues and content-derived duration

Motion Canvas exposes `yield* waitUntil('explain-cache');`; Manim Voiceover uses `run_time=tracker.duration`. Borrow the timing ergonomics while preparing audio and cues before pure sampling. A sequential hd builder can describe narrative order without becoming a render-time coroutine. **AI value:** changing narration updates measured timing rather than leaving guessed frame constants scattered through a video. [Motion Canvas time events](https://motioncanvas.io/docs/time-events/), [Manim Voiceover](https://docs.manim.community/en/stable/guides/add_voiceovers.html).

### 4. Select text separately from treating it

AE's actual selector expression is `selectorValue * textIndex/textTotal`. Selection weights and animated properties are separate. Give hd concrete helpers such as word rise or spoken-word emphasis, backed by reusable selectors over words, shaped clusters, lines and source spans. **AI value:** “emphasize these words” becomes a concise operation; the same selection can drive color, position or opacity. Preserve source identity through layout and appearance changes. [Adobe text animators](https://helpx.adobe.com/after-effects/desktop/animating-text/text-animation/animating-text.html).

### 5. Prepare correspondence before animating change

Shiki's real precompilation expression is `machine.commit(code).current`. It separates token matching from presentation. Prepare the two layouts and their correspondence once, then sample a morph; permit explicit overrides for ambiguous tokens. **AI value:** the agent supplies before/after code and a focus span, rather than dozens of coordinates. Text, code, shapes and shared layout objects need appropriate matching policies, not a universal guessed morph. [Shiki API](https://shiki.style/packages/magic-move), [maintainer explanation](https://antfu.me/posts/shiki-magic-move).

### 6. Treat semantic content as an effect source

Particular's **vendor controls** include `Emit From: Faces` and `Layer Sampling: Particle Birth Time`; its dedicated Text/Mask emitter also follows edges. A text source can supply readable words, outlines and particle targets without being globally flattened. **AI value:** particles gathering into a title or sparks tracing a logo become normal content operations. Stable samples can scatter and return to their own targets; birth-time capture and current-time attachment must be distinct. [Particular Text/Mask emitter](https://help.maxon.net/rg/en-us/Content/html/21-Trapcode-Particular-emitter-text-mask-emitter.html).

### 7. Small controls for composable appearance

A real Nuke invocation is `nuke.nodes.Glow(size=24, brightness=1.4)`, composed from documented node/knob APIs. Offer ready-to-use glow, sweep, glass, displacement and film treatments, with explicit order and scope. Image transitions receive both sampled images and progress; clip composition supplies their source times. **AI value:** a few artistic decisions produce a recognizable look; padding, alpha and sampling details remain the library's responsibility. Retain an editable semantic source alongside any image branch. [Nuke Glow](https://learn.foundry.com/nuke/content/reference_guide/filter_nodes/glow.html), [Python API](https://learn.foundry.com/nuke/developers/latest/pythondevguide/basics.html), [Universe VHS Transition](https://help.maxon.net/rg/en-us/Content/html/Transitions_vhs-transition.html).

### 8. Separate repetition, traversal and lifetime

Motion's **vendor controls** include `Traversal: Ease In/Out` and `Loops: 1`. A replicator distributes existing elements; its sequence traverses them. A particle emitter additionally assigns births and lifetimes. **AI value:** icon waves, radial pulses and spark bursts reuse a small vocabulary without thousands of hand-authored nodes. Stable IDs and age curves make revisions predictable. Keep a directly sampled subset separate from interacting simulations. [Sequence Replicator controls](https://support.apple.com/en-au/guide/motion/motn1531eacd/6.3/mac/15.6), [Particular lifetime curves](https://help.maxon.net/rg/en-us/Content/html/09-Trapcode-Particular-using-curves.html).

### 9. Temporal effects consume timed clips

Nuke's documented knobs support `nuke.nodes.TimeEcho(framesbehind=5, framesfade=5)`. Echo needs several source times; a single current `Node` has no history. Put echo, retiming and shutter sampling on `Clip`, with explicit boundaries and source/local/output clocks. **AI value:** “four fading silhouettes” has precise, inspectable meaning and remains valid when rendered out of order. Nuke's count includes the current frame; AE's echo count adds repetitions, so Nippo must choose one unambiguous convention. [Nuke TimeEcho](https://learn.foundry.com/nuke/content/reference_guide/time_nodes/timeecho.html), [AE Echo](https://helpx.adobe.com/lu_en/after-effects/using/time-effects.html).

### 10. An agent needs inspectable evidence

Rive documents `rive myproject --verify` and `rive inspect --summary`. Extend Nippo's existing compile/lint/still/sheet loop with source-linked bounds, cue/media ranges, missing assets and representative samples. **AI value:** an agent can distinguish invalid code, invalid timing and a visually poor result. Typed diagnostics and complete working examples should teach the API; do not assume professional expertise. Prepared effect dependencies also let the thin host report failures in the vocabulary of the authored video. [Rive agent workflow](https://rive.app/docs/cli/agents), [FxPlug prepared rendering](https://developer.apple.com/documentation/professional-video-applications/rendering-in-fxplug.md).

## Appendix B. Comparison matrix across twelve concepts

Research snapshot: 2026-12-04. **These symbols describe the surveyed product's role and documented capability, not quality scores or a count of supported subfeatures.** A `C` in graphics does not mean every shader/3D/HDR feature is present, and a `C` in pipeline does not imply GPU-only processing or superiority in a benchmark. The two tables contain the same 37 rows and together cover all 12 concepts. Evidence and limitations are in Appendix C; column 10 primarily describes editor/preview capabilities, while headless checks appear in column 11.

**Key:** **C** = substantial built-in/core capability; **S** = specialized or limited subset; **E** = primarily supplied by an extension, host or custom integration; **—** = outside the surveyed product's purpose; **?** = not sufficiently verified. For AI, **C** means a documented agent-oriented interface/workflow, **S** means code/data can be authored and checked programmatically or explicit AI assistance is narrower, **E** means general host scripting/integration rather than an agent-oriented product contract. This does not measure how reliably a given LLM writes the API.

**Concepts:** 1 time; 2 animation; 3 identity/morphing; 4 typography; 5 graphics/effects/3D; 6 media; 7 editing; 8 data/diagrams; 9 templates/variants; 10 authoring UI/iteration; 11 AI authoring/verification; 12 render/export pipeline.

**Scope note:** UI/iteration and interoperability observations describe the surveyed tools. Nippo's implementation scope excludes browser/UI/editor-project compatibility and general GPU/3D authoring. Professional effects are the adoption priority.

### Concepts 1–6

| Tool / surveyed scope | 1 Time | 2 Animation | 3 Identity / morph | 4 Typography | 5 Graphics / VFX | 6 Media |
|---|:---:|:---:|:---:|:---:|:---:|:---:|
| Remotion | C | C | E | C | C | C |
| Motion Canvas | C | C | C | C | S | S |
| Revideo | C | C | C | C | S | C |
| Manim Community | C | C | C | C | C | S |
| ManimGL | C | C | C | C | C | S |
| Theatre.js + host renderer | C | C | E | E | E | S |
| Rive + runtimes | C | C | S | C | S | S |
| Lottie + lottie-web | C | C | S | S | S | ? |
| After Effects + expressions/SDK | C | C | C | C | C | C |
| MoviePy | C | S | — | S | S | C |
| FFmpeg filter graphs | C | S | — | S | C | C |
| Editly | S | S | — | S | S | C |
| Diffusion Studio Core | C | C | — | C | S | C |
| GStreamer Editing Services | C | C | — | E | E | C |
| MLT | C | C | — | E | S | C |
| OpenTimelineIO | C | S | — | — | — | S |
| Blender Python + VSE | C | C | C | C | C | C |
| Mediabunny | C | — | — | — | — | C |
| Shiki Magic Move | S | S | C | S | S | — |
| Keynote Magic Move | S | S | C | S | S | ? |
| Screen Studio | S | S | — | S | S | C |
| Descript | C | S | S | C | S | C |
| Penrose + Bloom | S | S | C | S | S | — |
| Typst | — | — | — | C | S | — |
| Apple Motion + FxPlug | C | C | S | C | C | C |
| Resolve Fusion / Fusion Studio | C | C | S | C | C | C |
| Nuke / Nuke Studio | C | C | S | S | C | C |
| Houdini + Copernicus | C | C | C | S | C | S |
| Unreal Niagara + Sequencer/MRQ | C | C | S | S | C | S |
| TouchDesigner | C | C | S | ? | C | S |
| Notch 2026.2 | C | C | S | ? | C | S |
| Cinema4D + MoGraph | C | C | S | S | C | ? |
| Cavalry | C | C | S | C | C | ? |
| Sapphire effects + host | S | E | — | E | C | E |
| Red Giant Particular / Universe + host | S | S | — | E | C | E |
| Bevy + Hanabi + bevy_vello reference | S | C | S | S | C | E |
| Existing Nippo snapshot | S | S | — | S | S | S |

### Concepts 7–12

| Tool / surveyed scope | 7 Editing | 8 Data / diagrams | 9 Templates / variants | 10 UI / iteration | 11 AI / verification | 12 Pipeline |
|---|:---:|:---:|:---:|:---:|:---:|:---:|
| Remotion | S | E | C | C | C | C |
| Motion Canvas | S | E | S | C | S | S |
| Revideo | S | E | C | C | S | C |
| Manim Community | S | C | E | S | S | S |
| ManimGL | S | C | E | C | S | S |
| Theatre.js + host renderer | — | E | C | C | S | E |
| Rive + runtimes | S | E | C | C | C | S |
| Lottie + lottie-web | — | E | S | E | S | S |
| After Effects + expressions/SDK | S | E | C | C | E | C |
| MoviePy | S | E | S | E | S | S |
| FFmpeg filter graphs | S | E | E | E | S | C |
| Editly | S | E | C | E | S | S |
| Diffusion Studio Core | C | E | S | C | S | C |
| GStreamer Editing Services | C | — | E | E | S | C |
| MLT | C | E | E | E | S | C |
| OpenTimelineIO | C | — | S | E | S | S |
| Blender Python + VSE | C | E | E | C | E | C |
| Mediabunny | S | — | — | E | S | C |
| Shiki Magic Move | — | — | S | S | S | E |
| Keynote Magic Move | S | ? | ? | C | ? | ? |
| Screen Studio | S | — | S | C | C | S |
| Descript | C | — | C | C | C | S |
| Penrose + Bloom | — | C | C | S | S | S |
| Typst | — | S | C | S | S | S |
| Apple Motion + FxPlug | S | E | C | C | ? | C |
| Resolve Fusion / Fusion Studio | C | E | C | C | E | C |
| Nuke / Nuke Studio | C | E | C | C | E | C |
| Houdini + Copernicus | — | S | C | C | E | C |
| Unreal Niagara + Sequencer/MRQ | S | S | C | C | E | C |
| TouchDesigner | — | S | E | C | E | S |
| Notch 2026.2 | E | S | C | C | S | C |
| Cinema4D + MoGraph | — | S | E | C | E | S |
| Cavalry | S | C | C | C | E | S |
| Sapphire effects + host | S | — | C | S | E | E |
| Red Giant Particular / Universe + host | S | — | C | S | E | E |
| Bevy + Hanabi + bevy_vello reference | — | E | E | S | E | S |
| Existing Nippo snapshot | S | E | S | — | S | S |

## Appendix C. Tool reference, real APIs and documented pain points

API fragments omit setup. Vendor control notation is not executable code. Issue status is the status observed during the December 4 research snapshot; reports establish failure modes rather than prevalence. Closed defects are historical evidence. Unverified or listing-only evidence is qualified. No new benchmark or runtime test is implied.

### Code-first motion and animation

#### Remotion

**Time/animation:** independently sampled frames; interpolation, springs, nested local timing and metadata preparation. **API:** `const frame = useCurrentFrame();`. Its strengths are ordinary components, props and a broad production library. Current documentation includes pixel effects and ThreeWebGPUCanvas, so a DOM-only comparison is inaccurate. New guidance favors timing props on content components over direct Sequence use. **Limit:** CSS animation clocks and timers can flicker because frames render out of order; decoder-cache pruning also caused reported slowdown in [discussion #3070](https://github.com/orgs/remotion-dev/discussions/3070). [Core](https://www.remotion.dev/docs/idea), [timing](https://www.remotion.dev/docs/sequence), [Three/WebGPU](https://www.remotion.dev/docs/three), [frame independence](https://www.remotion.dev/docs/troubleshooting/css-animations).

#### Motion Canvas

**Time/animation:** TypeScript generators advance a scene; signals, refs, concurrent groups and named events drive properties. **API:** `yield* code().code('const nine = 9;', 0.6);`. It excels at readable sequential explanations and semantic code animation. **Limit:** issue [#1200](https://github.com/motion-canvas/motion-canvas/issues/1200), open at retrieval, requests better caching for slow iteration near the end of large scenes. It does not establish a universal seek algorithm. Node shaders are documented as experimental GLSL, not a stable WGSL API. [Flow](https://motioncanvas.io/docs/flow/), [Code](https://motioncanvas.io/docs/code/), [shaders](https://motioncanvas.io/docs/shaders/).

#### Revideo

**Time/animation:** Motion Canvas-derived generator scenes and signals, with media following the scene clock. **API fragment:** `yield* waitFor(1);`. Its useful distinction is media-oriented rendering, reusable parameters and partial-render/concatenation operations. **Limit:** open issue [#373](https://github.com/midrender/revideo/issues/373) reports only the first scene's audio surviving a multi-scene export. Claims of abandonment in comments were not verified. Other codec/color complaints were only verified at issue-list level. [Quickstart](https://midrender.com/revideo/docs/guide/installation-and-setup), [flow](https://midrender.com/revideo/docs/animations/flow), [rendering source](https://github.com/midrender/revideo/blob/main/packages/docs/src/content/guide/rendering-videos.mdx).

#### Manim Community

**Time/animation:** a mutable Scene executes `play`/`wait`; run times, rate functions and lagged groups schedule transformations. **API:** `self.play(Transform(square, circle))`. Its distinctive contribution is semantic math, axes, geometry and separate TeX/shape matching. **Limit:** OpenGL SVG-transform issue [#4182](https://github.com/ManimCommunity/manim/issues/4182) is closed and should be treated as historical renderer-parity evidence. TeX installation/conversion remains an integration concern, illustrated by [#4632](https://github.com/ManimCommunity/manim/issues/4632). [Quickstart](https://docs.manim.community/en/stable/tutorials/quickstart.html), [TeX matching](https://docs.manim.community/en/stable/reference/manim.animation.transform_matching_parts.TransformMatchingTex.html).

#### ManimGL

**Time/animation:** sequential Scene/play/wait, with a separate `manimlib` implementation and OpenGL workflow. **API:** `self.play(ShowCreation(square)); self.embed()`. Interactive scene manipulation and 3D examples are strengths. **Limit:** Community and ManimGL examples are not interchangeable; the README says documentation is still developing. Open issue [#2446](https://github.com/3b1b/manim/issues/2446) reports TeX-to-SVG conversion failures. This is evidence for dependency and version clarity, not a general GPU-performance verdict. [Official examples](https://3b1b.github.io/manim/getting_started/example_scenes.html), [repository](https://github.com/3b1b/manim).

#### Theatre.js

**Time/animation:** a sequence playhead in seconds evaluates typed object properties and serialized keyframes; a separate renderer consumes them. **API:** `sheet.object('box', {x: 0}); sheet.sequence.position = 1;`. It shows how property schemas and curves can be inspectable. **Limit:** open [#411](https://github.com/theatre-js/theatre/issues/411) discusses the missing convenient programmatic track-creation path; transactions can still keyframe already-sequenced properties. Its model is code-defined objects plus editable state, not arbitrary source-expression round-tripping. [Core API](https://www.theatrejs.com/docs/latest/api/core), [transactions](https://www.theatrejs.com/docs/latest/api/studio), [project state](https://www.theatrejs.com/docs/latest/manual/projects).

#### Rive

**Time/animation:** linear animations advance by elapsed seconds; state machines add inputs and transition history. **API:** `animation.advance(dt); animation.apply(1);`. Portable artboards, blending and an explicit agent CLI are strengths. **Limit:** open runtime [#402](https://github.com/rive-app/rive-wasm/issues/402) reports large time advances failing to reproduce small-step results. A state machine therefore needs a tested replay/bake policy, not an assumed seek setter. Current Luau and AnimaScript documentation should not be conflated without release mapping. [Low-level runtime](https://rive.app/docs/runtimes/web/low-level-api-usage), [CLI](https://rive.app/docs/cli/overview), [AnimaScript](https://rive.app/rasc/docs/getting-started.html).

#### Lottie / lottie-web

**Time/animation:** exported frame ranges, property keyframes and temporal/spatial curves; the player seeks by frame or milliseconds. **API:** `anim.goToAndStop(30, true);`. It provides a large reusable vector-motion asset ecosystem. **Limit:** support for expressions, masks and other features varies by renderer/platform. Open [#3211](https://github.com/airbnb/lottie-web/issues/3211) reports marker coordinates becoming inconsistent with nonzero in-points or segments. Do not equate nominal Lottie support with complete AE compatibility. [Runtime API](https://github.com/airbnb/lottie-web/wiki/Usage), [feature matrix](https://github.com/airbnb/lottie/blob/master/supported-features.md).

#### After Effects expressions and effects

**Time/animation:** compositions, layers, precomps, keyframes and expressions, with seconds-based property sampling. **API:** `thisComp.layer(thisLayer, -1).position.valueAtTime(time - .5)`. Text animators, ordered effects and tiny procedural expressions are distinctive strengths. **Limit:** an Adobe-hosted expert discussion explains different self/other-property expression sampling semantics; it is not a maintainer guarantee. Particle Playground's official documentation warns about computation cost and 8-bpc limits. Adding indexed scripting properties can invalidate references. [Expressions](https://helpx.adobe.com/after-effects/desktop/work-with-expressions/expression-examples/expression-examples.html), [discussion](https://community.adobe.com/questions-529/can-t-add-a-value-to-the-current-effect-expression-55083), [simulation limits](https://helpx.adobe.com/after-effects/desktop/apply-effects-and-animation-presets/list-of-effects/simulation-effects.html), [scripting reference](https://ae-scripting.docsforadobe.dev/property/propertygroup/).

### Code-first editing and media

#### MoviePy v2

**Time/animation:** lazy clips expose `get_frame(t)` in seconds; transformations and positioning can be functions of time. **API:** `VideoFileClip('screen.mp4').subclipped(4, 8)`. Its small clip algebra makes compositing and scientific Python generation approachable. **Limit:** the normal NumPy image path is not Nippo's required GPU raster path. Open [#2507](https://github.com/Zulko/moviepy/issues/2507) reports a 119/120-frame duration-precision problem; [#2506](https://github.com/Zulko/moviepy/issues/2506) reports a compositing slowdown. These are reports, not controlled comparisons. [v2 modification model](https://zulko.github.io/moviepy/user_guide/modifying.html), [Clip API](https://zulko.github.io/moviepy/reference/reference/moviepy.Clip.Clip.html).

#### FFmpeg filter graphs

**Time/animation:** timestamped streams, PTS expressions, timed filter parameters and synchronized inputs. **Real filter fragment:** `trim=start=4:end=8,setpts=(PTS-STARTPTS)/2`. This selects and speeds video; audio needs its own corresponding operation. Codec, audio and muxing breadth are unmatched in this survey's infrastructure layer. **Limit:** `xfade` requires matching frame rate, dimensions, pixel format and time base; ordinary filters are not necessarily GPU operations. Accurate seeking can require decoding from an earlier seek point. [Filter documentation](https://ffmpeg.org/ffmpeg-filters.html#xfade), [CLI/seek semantics](https://ffmpeg.org/ffmpeg.html).

#### Editly

**Time/animation:** a sequence of clips containing overlaid layers; duration may derive from media. Preset transitions, zoom/pan and custom layers provide motion. **Schema fragment:** `{duration: 3, layers: [{type: 'title', text: 'Ship it'}]}`. Its short recipes and fitting defaults suit simple assembly. **Limit:** open [#261](https://github.com/mifi/editly/issues/261) requests nested sequences and describes overlays spanning transitions as awkward. Linux headless-GL setup is a documented deployment concern. Old memory-failure reports were not established as a current leak. [README/API](https://github.com/mifi/editly).

#### Diffusion Studio Core v4

**Time/animation:** compositions contain clips with seconds-based ranges, delays and property keyframes; duration derives from the final visible clip. **API:** `video.range = [4, 8]; video.delay = -4;`. Reusable sources and streaming export are useful abstractions. **Limit:** v4 changed timing units and removed legacy clip classes, making mixed-version examples unsafe. The Safari rendering issue [#62](https://github.com/diffusionstudio/core/issues/62) is closed; the >30-clip freeze report [#86](https://github.com/diffusionstudio/core/issues/86) was only verified from its listing. [Migration](https://docs.diffusion.studio/docs/v3-v4), [video API](https://docs.diffusion.studio/docs/clips/video), [rendering](https://docs.diffusion.studio/docs/rendering).

#### GStreamer Editing Services

**Time/animation:** timelines, tracks and layers hold clips with separate placement, in-point and duration; control sources interpolate properties. **CLI:** `ges-launch-1.0 +clip /path/to/media inpoint=4.0 duration=2.0 start=4.0`. Editing operations enforce coherence and support ripple/roll/trim semantics. **Limit:** overlap arrangements have explicit restrictions; disabling edit validation removes guarantees and can break playback. Some time effects are refused if a clip cannot adapt. This is documented behavior, not a claimed GitHub defect. [Timeline](https://gstreamer.freedesktop.org/documentation/gst-editing-services/gestimeline.html), [Clip](https://gstreamer.freedesktop.org/documentation/gst-editing-services/gesclip.html), [CLI](https://gstreamer.freedesktop.org/documentation/tools/ges-launch.html).

#### MLT

**Time/animation:** producers generate frames; playlists arrange cuts; tractors combine tracks. Property curves support several interpolation modes. **CLI:** `melt first.mp4 in=0 out=99 second.mp4 in=50 out=149`. Reusable producers and explicit cut ranges are useful; these ends are inclusive. **Limit:** GPU acceleration can incur expensive transfers between subsystems. Maintainer discussions describe that cost and emerging shared-Vulkan work; [PR #1363](https://github.com/mltframework/mlt/pull/1363) was open, not a released guarantee. [XML model](https://www.mltframework.org/docs/mltxml/), [animation](https://www.mltframework.org/docs/propertyanimation/), [discussion #1259](https://github.com/mltframework/mlt/discussions/1259).

#### OpenTimelineIO

**Time/animation:** value/rate time, source ranges, clips, stacks, transitions and effect metadata. **API:** `otio.opentime.RationalTime(120, 30)`. It cleanly distinguishes source media from timeline placement. **Limit:** OTIO describes editorial intent; it neither renders nor universally evaluates effects. Source ranges can exceed available media, and arbitrary effect interchange remains negotiated, as [discussion #921](https://github.com/AcademySoftwareFoundation/OpenTimelineIO/discussions/921) illustrates. The name RationalTime is not a promise of arbitrary-precision arithmetic. This is a conceptual reference, not a Nippo interchange commitment. [Architecture](https://opentimelineio.readthedocs.io/en/latest/tutorials/architecture.html), [timeline structure](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-timeline-structure.html).

#### Blender Python and sequencer

**Time/animation:** scene frames, strips, trims, channels and F-curves; scene strips can incorporate rendered 3D. **API:** `strip.keyframe_insert(data_path='blend_alpha', frame=16)`. Blender unifies scene creation, animation, compositing and editing. **Limit:** many operators depend on execution context, making automation brittle; data APIs are preferable where available. Sequencer developer notes describe cache and GPU work rather than a verified universally resident GPU path. The surveyed strip-creation examples use Blender 4.5 naming and were not executed. [SequenceEditor](https://docs.blender.org/api/4.5/bpy.types.SequenceEditor.html), [operator gotchas](https://docs.blender.org/api/5.0/info_gotchas_operators.html), [developer meeting](https://devtalk.blender.org/t/2026-04-28-sequencer-meeting/45123).

#### Mediabunny

**Time/animation:** timestamped packets and decoded samples; it is a media library, not an animation engine. **API:** `const frame = await sink.getSample(5);` on `VideoSampleSink`. Batch timestamp sampling and sequential iteration distinguish sparse access from playback. **Limit:** retained decoded samples consume resources and can stall decoder output; ownership and disposal matter. [Issue #303](https://github.com/Vanilagy/mediabunny/issues/303) discusses seeking/retention, while [#333](https://github.com/Vanilagy/mediabunny/issues/333) distinguishes accurate trimming from fast packet copying. Proposed cursor APIs were not assumed released. [Quickstart](https://mediabunny.dev/guide/quick-start), [sample sink](https://mediabunny.dev/api/VideoSampleSink).

### Specialized authoring and layout

#### Shiki Magic Move

**Time/animation:** a code change triggers a duration-based transition between keyed tokens, with optional stagger. **API:** `machine.commit(code).current`. Its strength is token correspondence and precompiled steps. **Limit:** it matches text/tokens, not arbitrary program semantics; repeated tokens can be ambiguous. The old precompiled React animation defect [#39](https://github.com/shikijs/shiki-magic-move/issues/39) is closed. A larger-token performance report [#1315](https://github.com/shikijs/shiki/issues/1315) was only verified at issue-list level, so no performance figures are reproduced. [API](https://shiki.style/packages/magic-move), [algorithm](https://antfu.me/posts/shiki-magic-move).

#### Keynote Magic Move

**Time/animation:** two slide states plus duration and acceleration; matching objects interpolate while unmatched ones enter or leave. **Documented control:** `Magic Move → Match: By Word`. The powerful abstraction is two meaningful layouts rather than individually authored property curves. **Limit:** Apple says it works best when slides share an object; arbitrary unrelated topology is not guaranteed. No public Magic Move scripting signature was verified, so the control notation is intentionally not code. [Apple guide](https://support.apple.com/en-il/guide/keynote/tanff5ae749e/mac), [walkthrough](https://education.apple.com/learning-center/T024609A-en_US).

#### Screen Studio

**Time/animation:** recorded media with trim/speed and zoom ranges; click metadata informs automatic framing. **Documented control:** `Zoom range: Auto / Manual`. Smooth camera/cursor treatment makes recordings presentable with little manual work. **Limit:** auto zoom does nothing in ranges without clicks. Version 4.2.1's official local MCP is documented, but exact method schemas were not verified. Its changelog fixes for stuck exports and transcription are historical, not asserted current defects. [Auto zoom](https://screen.studio/guide/auto-zoom), [changelog](https://screen.studio/changelog).

#### Descript

**Time/animation:** transcript words map to source-media intervals; scenes/layers add start/end keyframes and text animation. **API:** `POST https://descriptapi.com/v1/jobs/agent`, with `project_id` and `prompt`. Speech becomes an editable temporal document, and agent jobs perform semantic edits. **Limit:** alignment needs word-boundary adjustment; ASR timestamps should not be treated as exact cuts. Only one import or agent edit can run on a project at once. Export claims differed between marketing and endpoint documentation during research. [Agent endpoint](https://help.descript.com/developers/api-reference/agent/create-agent-edit), [wordbar](https://help.descript.com/script-editing/the-wordbar), [concurrency limits](https://help.descript.com/developers/guides/rate-limiting).

#### Penrose and Bloom

**Time/animation:** Penrose compiles semantic relations and style into a layout optimization; Bloom adds reactive inputs and time. **API:** `const converged = optimize(compiled.value);`, assuming successful compilation. Relations replace manual coordinates. **Limit:** objectives can compete and local minima require resampling. The brittleness report [#766](https://github.com/penrose/penrose/issues/766) is closed through staged optimization, not evidence that staging is absent. Accepted layouts should be retained for repeatability; Bloom's continuity/reactivity trade-off does not establish pure frame evaluation. [API](https://penrose.cs.cmu.edu/docs/ref/api), [constraints](https://penrose.cs.cmu.edu/docs/ref/constraints), [Bloom](https://penrose.cs.cmu.edu/bloom-docs/classes/DiagramBuilder).

#### Typst

**Time/animation:** document/math layout compilation, with no motion clock; prepared vector results can be reused over time. **CLI:** `typst compile formula.typ formula.svg --font-path fonts --ignore-system-fonts`. It provides compact math and rich layout. **Limit:** its own SVG text becomes outlines, so semantic identities must be retained separately. Open [#7791](https://github.com/typst/typst/issues/7791) concerns text inside embedded SVGs, which should not be assumed outlined. Typst syntax is not LaTeX compatibility, and fonts must be pinned for repeatability. [Math](https://typst.app/docs/reference/math/), [SVG](https://typst.app/docs/reference/svg/), [fonts](https://typst.app/docs/reference/text/text/).

### Professional motion and compositing

#### Apple Motion and FxPlug

**Time/animation:** composition time drives keyframes and duration-based behaviors; replicators sequence existing elements while particles have births and lifetimes. **Vendor control:** `Sequence Replicator → Traversal: Ease In/Out`. FxPlug separately exposes `renderDestinationImage(_:sourceImages:pluginState:at:)` for prepared image processing; it is not general Motion scripting. **Limit:** behavior order can override earlier results. Large/video particle sources and offscreen live particles have documented costs. No general public authoring API was verified. [Behavior order](https://support.apple.com/en-tm/guide/motion/motn37e7cbc2/mac), [particle source costs](https://support.apple.com/guide/motion/using-graphics-in-particle-systems-motn14e89742/mac), [FxPlug](https://developer.apple.com/documentation/professional-video-applications/rendering-in-fxplug.md).

#### Resolve Fusion / Fusion Studio

**Time/animation:** frame/timecode graphs, splines, expressions and temporal operators; Resolve adds surrounding editorial time. **FusionScript:** `comp.Merge1.Blend = comp.BezierSpline(); comp.Merge1.Blend[50] = 0`. The fragment assumes an existing Merge and comes from the official 2016 scripting guide, not an executed current-version test. Masks, effects, particles and reusable macros share a coherent composition model. **Limit:** current release notes record memory and styling fixes; mixed GPU support does not prove every node remains resident. Full current manuals were not retrieved. [Scripting p.52](https://documents.blackmagicdesign.com/UserManuals/Fusion8_Scripting_Guide.pdf#page=52), [features](https://www.blackmagicdesign.com/products/fusion/compare), [release notes](https://www.blackmagicdesign.com/support/partial/llm-release-notes-summary).

#### Nuke / Nuke Studio

**Time/animation:** a frame-sampled image graph with animated knobs, expressions and time-remapping nodes. **API:** `blur['size'].setValueAt(30, 25)`, after enabling animation. Its strengths are explicit compositing, channels, bounds and transform concatenation. **Limit:** documented BlinkScript constraints include out-of-bounds hazards and GPU driver timeouts; accelerator results can differ. The 16.1v5 notes contain both fixes and remaining issues, which must not be conflated. Context-independent `nuke.nodes.*` construction is preferable to selection-sensitive creation for automation. [Python animation](https://learn.foundry.com/nuke/developers/latest/pythondevguide/animation.html), [BlinkScript limits](https://learn.foundry.com/nuke/17.0/content/comp_environment/blinkscript/limitations_issues.html), [concatenation](https://learn.foundry.com/nuke/current/content/comp_environment/transforming_elements/node_concatenation.html).

#### Houdini and Copernicus

**Time/animation:** procedural networks cook at time; solvers additionally require previous steps. Attributes, curves and VEX drive motion; Copernicus processes images on the GPU. **VEX:** `@pscale = 0.02 * (1.0 - @nage);`. Stable particle IDs and age-based rules are valuable. **Limit:** simulation caches can disagree with current parameters; loading a cache does not restore its generating network. Copernicus may spill to main memory under pressure. Neither VEX generally nor every Houdini operation is GPU execution. [Attributes](https://www.sidefx.com/docs/houdini/dopparticles/attributes.html), [File Cache](https://www.sidefx.com/docs/houdini/nodes/sop/filecache), [Copernicus memory](https://www.sidefx.com/docs/houdini/copernicus/cooking.html).

#### Unreal Niagara, Sequencer and Movie Render Queue

**Time/animation:** simulation stages and module parameters are driven by engine time or Sequencer; caches and a stateless subset offer different sampling options. **API:** `Component->SeekToDesiredAge(2.5f);`, requiring the appropriate component setup. Lifetime modules and exposed parameters are useful references. **Limit:** seeking may reset/resimulate; a seed is not constant-time seeking. Stateless emitters restrict custom modules, while point-cache interpolation does not generalize to grids or absent birth/death samples. [Component API](https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/Niagara/UNiagaraComponent?application_version=5.8), [stateless subset](https://dev.epicgames.com/documentation/unreal-engine/niagara-lightweight-emitters-overview), [cache semantics](https://dev.epicgames.com/documentation/unreal-engine/caching-and-reusing-your-system).

#### TouchDesigner

**Time/animation:** a cooking dataflow network combines time, channels, expressions, feedback and simulations. **GLSL TOP fragment:** `texture(sTD2DInputs[0], vUV.st)`. Current documentation uses Vulkan/GLSL; typed image inputs and population attributes support broad procedural effects. **Limit:** Feedback TOP and integrated particles carry history, so moving the timeline cursor is not proof of independent sampling. Initialization and retained images matter. A forum particle fix was observed but its precise URL was not retained, so no defect claim relies on it here. [GLSL TOP](https://docs.derivative.ca/Write_a_GLSL_TOP), [Particle POP](https://docs.derivative.ca/Particle_POP), [Feedback TOP](https://docs.derivative.ca/Feedback_TOP).

#### Notch 2026.2

**Time/animation:** timelines, modifiers and simulation controls drive particles, cloners and effects. **JavaScript API fragment:** `UpdateContext.LocalTime`. Its strength is coherent, reusable VFX with exposed controls and several rendering-quality choices. **Limit:** renderer choice changes cost and quality; deterministic simulation does not establish arbitrary-time or cross-device equivalence. The old particle determinism checkbox was removed in 2026.1, so older tutorials can mislead. A documentation-search MCP was verified, not a general authoring-control API. [Current manual](https://manual.notch.one/2026.2/en/), [NURA](https://manual.notch.one/2026.2/en/docs/learning/lighting-and-renderers/nura-rendering-architecture/), [2026.1 notes](https://manual.notch.one/2026.1/en/).

#### Cinema 4D MoGraph

**Time/animation:** keyframes, generators, effectors and fields operate on clone populations; dynamics may require caches. **Python API:** `md.GetArray(c4d.MODATA_MATRIX)`, in a valid MoData context. Placement and field-driven changes to position, size, color and rotation are the transferable concepts. **Limit:** evaluation context and mutable caches matter; the SDK documents extra setup for programmatically created legacy falloff behavior. No authoritative current GitHub issue tracker was verified, and historical cached-matrix examples are not asserted current defects. [MoGraph SDK](https://developers.maxon.net/docs/py/2026_2_0/modules/c4d.modules/mograph/index.html), [MoData](https://developers.maxon.net/docs/py/2026_2_0/modules/c4d.modules/mograph/MoData/index.html).

#### Cavalry

**Time/animation:** frame keyframes combine with procedural dependencies, behaviors, duplicators and deformers. **API:** `api.magicEasing(subMeshId, 'shapePosition.y', startFrame, 'BounceOut');`. Its strength is inspectable procedural recipes, including generating animation code from authored objects. **Limit:** attribute paths are string-based. The official Web Player is marked unavailable/on hold; its documented Skia/WebGL2 runtime should not be described as WebGPU. Public tracker bodies were inaccessible, so no unresolved bug is asserted. [Scripting example](https://cavalry.studio/docs/tech-info/scripting/scripting-getting-started/), [shape scripting](https://cavalry.studio/docs/nodes/shapes/javascript-shape/), [player status](https://cavalry.studio/docs/web-player/api/).

#### Boris Sapphire

**Time/animation:** host time and keyframes drive effects; spatial treatments use current images and temporal treatments sample other times. **Vendor controls:** `S_Glow: Threshold, Brightness, Glow Width`. The catalogue and S_Effect combinations provide polished, adjustable treatments. **Limit:** official notes document large-format defocus costs, possible GPU timeouts and host-dependent fallback behavior. Some defaults or FilmBurn stamps can change with versions/trimming. These limits argue for versioned recipes and explicit GPU capability checks, not importing proprietary binaries. [Glow](https://borisfx.com/documentation/sapphire/ae/glow/), [S_Effect](https://borisfx.com/documentation/sapphire/ae/effect/), [known issues](https://borisfx.com/documentation/sapphire/ofx/general-info/).

#### Red Giant Particular and Universe

**Time/animation:** Particular combines emission and particle-age curves; Universe offers host-timed image treatments and transitions. **Vendor controls:** `Size Over Life`, `Opacity Over Life`, `Random Seed`. Useful finished looks are assembled from configurable blocks. **Limit:** a source/property sampled at birth differs from one updated at current time. Layer Emitter documentation also warns about stale-cache jerkiness and excludes shape layers; Text/Mask is a distinct source mode. No general headless authoring SDK was verified. [Designer](https://help.maxon.net/rg/en-us/Content/html/04-Trapcode-Particular-overview-of-the-designer.html), [layer-source limits](https://help.maxon.net/rg/en-us/Content/html/19-Trapcode-Particular-emitter-layer-emitter.html), [Text/Mask](https://help.maxon.net/rg/en-us/Content/html/21-Trapcode-Particular-emitter-text-mask-emitter.html), [VHS](https://help.maxon.net/uni/en-us/Content/html/vhs.html).

### Additional matrix rows

#### Existing Nippo snapshot

The audited implementation uses pure `view(Frame) -> Node`, frame tween/keyframe/spring helpers and reusable clips, followed by hd layout/display-list construction, Vello and FFmpeg. A real current authoring form is `clip(90, fn(f): title(f))`, with the view supplied by the project. Its strengths are the small frame contract, hd-owned logic and batched GPU path. Current gaps include semantic identity/morphing, general masks, per-word animation and media/effect layers; its checks are primarily compilation, still/contact-sheet output and basic lint. The native copy/locking/finalization findings are detailed in section 8. [Pinned time API](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/src/time/mod.hd), [scene API](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/src/scene/mod.hd), [lint](https://github.com/HerringtonDarkholme/nippo/blob/025e7c8f6b1cb767c76fbdb9032f9b7ab504ab5a/src/lint/mod.hd).

#### Bevy / Hanabi / bevy_vello reference

This matrix row records the previously surveyed engine alternative; it is not selected. Bevy exposes externally driven headless updates such as `app.update()`, while Hanabi supplies GPU particle systems and bevy_vello integrates vector rendering. Their state/update and simulation models require explicit time/replay policies for offline sampling. Independent crate versions do not establish a compatible turnkey stack. A broad native scene/ECS host conflicts with the selected hd-owned framework boundary, so this research contributes no dependency or roadmap commitment. [Externally driven headless example](https://github.com/bevyengine/bevy/blob/main/examples/app/externally_driven_headless_renderer.rs), [Hanabi](https://github.com/djeedai/bevy_hanabi), [bevy_vello](https://github.com/linebender/bevy_vello).
