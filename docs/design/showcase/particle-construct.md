# nippo — Particle Construct

## Production design specification

**Master:** 1920 × 1080 pixels · 30 fps · 58,000 ms · 1,740 frames · 120 BPM · 4/4.

**Direction:** Fine particles become useful forms: a wordmark, a time sample, a letter, a refracted edge, a value, a moving image, and a solid object. Mineral blue describes construction; lime marks the moment a form becomes complete. Dark material scenes alternate with pale editorial scenes. The three large visual events are the opening assembly, the glass refraction, and the final 3D wordmark.

**Reference:** The user-supplied particle-built nippo image establishes the material and blue-to-lime color direction. The generated contact sheet, opening image, and finale image are art-direction references. The dimensions, quantities, copy, and timings in this document govern implementation. In particular, the contact sheet's benchmark progress is illustrative; the production race must use recorded measurements.

**Timing decision:** The requested individual durations sum to 62.8 seconds. At 120 BPM in 4/4, a bar lasts 2 seconds. This specification prioritizes the requested 58-second master and bar-aligned starts, preserving all nine scenes and their order. The revised durations are **6 / 8 / 6 / 6 / 6 / 4 / 6 / 8 / 8 seconds**.

## 1. Master timeline

| Scene | Global interval, ms | Duration, ms | Output frame indices | Musical bars |
|---|---:|---:|---|---|
| 01 Intro | 0–6,000 | 6,000 | 0–179 | 1–3 |
| 02 How it works | 6,000–14,000 | 8,000 | 180–419 | 4–7 |
| 03 Text | 14,000–20,000 | 6,000 | 420–599 | 8–10 |
| 04 Surfaces and sound | 20,000–26,000 | 6,000 | 600–779 | 11–13 |
| 05 Data | 26,000–32,000 | 6,000 | 780–959 | 14–16 |
| 06 Footage | 32,000–36,000 | 4,000 | 960–1079 | 17–18 |
| 07 Depth | 36,000–42,000 | 6,000 | 1080–1259 | 19–21 |
| 08 Speed | 42,000–50,000 | 8,000 | 1260–1499 | 22–25 |
| 09 Finale | 50,000–58,000 | 8,000 | 1500–1739 | 26–29 |

All intervals are half-open: `[start, end)`. Frame `f` is evaluated at `f × 1000 / 30` ms. The final image is frame 1739, at 57,966.667 ms; the encoded presentation ends at 58,000 ms. A transition occupies time inside its scene allocation and never adds runtime. No cross-scene overlap is required in this design.

All animation times below are **milliseconds from the current scene's start**. For an event requiring a discrete frame, use `floor(ms × 30 / 1000 + 0.5)`. Evaluate continuous animation curves at the actual output-frame time. Audio remains sample accurate.

## 2. Design system

### 2.1 Palette

| Token | Hex | Use |
|---|---|---|
| Ink | `#0B1017` | Background of 01, 02, 04, 06, 07, 09; text on paper |
| Ink raised | `#171F2B` | Sample viewports; restrained shadow-side material |
| Paper | `#ECEEE7` | Background of 03, 05, 08; bottle label |
| White | `#F4F6EF` | Main text on ink; hero front faces; highlight midpoint |
| Muted on ink | `#A8B1BD` | Supporting labels on dark scenes |
| Muted on paper | `#505B62` | Supporting labels on pale scenes |
| Mineral blue | `#7B94EF` | Construction particles, secondary geometry, bottle, 3D side faces |
| Lime | `#C5F467` | Completion marker, selected glyph material, final chart bar, nippo race lane |
| Rule on paper | `#C8CEC5` | Chart baseline and empty race tracks |

Blue and lime are the only chromatic accents. The opening particle gradient uses blue → White → lime at normalized horizontal stops 0 / 0.55 / 1. Use gradients only on the particle material, the ribbon, refracted edges, and the shader-filled word. Standard copy is a solid color. Keep lime away from small text on Paper: use Ink for those labels.

### 2.2 Type

All text uses pinned project copies of Figtree (a geometric sans, as the scene designs `scene-*.jpg` set it) and JetBrains Mono. Disable discretionary ligatures in code and use tabular figures for counters and timers. Tracking is added after kerning.

| Role | Family / weight | Size | Tracking | Line height |
|---|---|---:|---:|---:|
| Display / result | Figtree 800 | 184 px | −3.7 px | 196 px |
| Headline | Figtree 800 | 112 px | −1.7 px | 122 px |
| Tagline | Figtree 700 | 84 px | −0.9 px | 96 px |
| Body | Figtree 600 | 40 px | 0 px | 52 px |
| Label | JetBrains Mono 400 | 24 px | 0 px | 32 px |
| Code | JetBrains Mono 400 | 32 px | 0 px | 44 px |
| Text-scene override | Figtree 800 | 112 px | −1.7 px | 128 px |
| Data-code override | JetBrains Mono 400 | 40 px | 0 px | 56 px |
| Formula | Typst math, regular | 160 px nominal | Native math spacing | 192 px |

Brand marks are outlined graphic assets. Make the lowercase `nippo` from Figtree ExtraBold 800, tracking +0.02 em; normalize its tight ink bounds to the stated logo rectangle. Make uppercase `NIPPO` the same way, from Figtree at about 850 and slanted as in `scene-09-finale.jpg`. This explicit normalization is confined to the logo assets; never stretch ordinary copy to fit.

At most three sizes are visible in any frame. The benchmark headline disappears before its 176 px ratio appears. Chart numbers, code, and math in Scene 05 occupy separate moments. Tiny perspective-projected bottle artwork is treated as surface artwork rather than an additional caption.

### 2.3 Layout and coordinates

The mandatory 5% text-safe rectangle is **x = 96…1824, y = 54…1026**. The working grid sits further inside it:

- Left / right margin: **144 px**.
- Top / bottom working margin: **96 px**.
- Twelve columns of **114 px**, with **24 px** gutters.
- Column left edge: `x(c) = 144 + 138c`, for `c = 0…11`.
- A span of `k` columns has width `138k − 24`.
- Full content width: **1632 px**.
- Vertical placement normally uses an **8 px** rhythm; exact video aspect ratios and text shaping may require fractional pixels.

Every composition table uses `(x, y, width, height)` in canvas pixels. A text box's `(x,y)` is the upper-left of its line box; use the font's ascent and descent to place the baseline inside that box. Text never auto-wraps except where a line break is explicitly shown. An unspecified property retains its most recently specified value. The initial visibility of an element with an entrance is zero. After its entrance, it holds until an explicit exit or the cut.

Transform origins are the center of an element's stated box, except bars, which scale around their bottom edge. Ordinary entrance translations remain within the safe area. Keep all visible title and label geometry inside the safe rectangle; do not use fly-through camera moves that take copy across the edges.

Layer numbers are compositing order, not world depth: **0 background; 5 field; 10 thread / underlays; 20 principal object; 30 copy; 40 foreground particles; 80 transition**. Elements on the same layer are drawn in table order. Foreground decoration is masked out of ordinary text boxes expanded by 16 px.

### 2.4 Motion vocabulary

Define `u = clamp((t − start) / duration, 0, 1)` and evaluate a cubic-bezier easing by solving its x component, not by substituting `u` directly into its y polynomial.

| Name | Curve | Typical use |
|---|---|---|
| Enter | `cubic-bezier(0.16, 1, 0.30, 1)` | 400–800 ms entrances; fast commitment, gentle landing |
| Move | `cubic-bezier(0.65, 0, 0.35, 1)` | Deliberate 600–1200 ms shape/position changes |
| Exit | `cubic-bezier(0.40, 0, 1, 1)` | 200–400 ms exits |
| Linear | `cubic-bezier(0, 0, 1, 1)` | Time cursors, footage clocks, recorded benchmark replay |

Default text entrance: opacity `0→1`, y offset `+24→0`, 400 ms, Enter, through a box-local reveal mask. Default text exit: opacity `1→0`, y offset `0→−16`, 200 ms, Exit. The opacity and transform share an easing. Word staggers are 100 ms; feature-line stagger is 100 ms. Use the explicit timeline when it overrides these defaults.

No generic spring is used. The finale's controlled overshoot is specified as explicit rotation and position keyframes. Never ease a benchmark counter or source-media clock.

### 2.5 Material rules

- **Depth:** Use true 3D only for the bottle and final wordmark. Glass is a composited surface. Other layouts remain flat.
- **Glow:** Particle radius 1.2–2.8 px; localized glow sigma 6 px at 0.20 opacity. A temporary sweep may reach sigma 12 px at 0.35 opacity. Ordinary text, code, math, chart bars, and benchmark tracks receive no glow.
- **Blur:** Glass background sigma 18–22 px; soft cast shadows sigma 18 px. Motion transition blur may reach sigma 4 px for at most 200 ms. Ordinary text remains sharp throughout its readable hold.
- **Chromatic separation:** Only the Scene 03 exit, at a maximum ±8 px, restricted to the outgoing shader word. No global RGB offset.
- **Grain:** Fixed-seed monochromatic grain, 0.006 opacity on Ink and 0.003 on Paper, applied below copy. Keep the noise pattern fixed between frames to avoid compression shimmer.
- **Vignette:** Ink scenes only, maximum 0.08 opacity at the corners, radius 1100 px around `(960,540)`. Disable it on paper.
- **Shadows:** Bottle and glass only. No card shadows under code, data, or benchmark labels.
- **Light sweep:** Mask to the object receiving it. Do not wash the entire frame or simulate a lens flare.

### 2.6 The recurring thread

The recurring graphic is one fine blue-to-lime current. Its default path is a cubic Bézier through `(-160,760), (520,1060), (1240,880), (2080,520)`. Stroke width 2 px, opacity 0.30, with a 6 px low-opacity glow on dark scenes. On paper it becomes an unglowing 1.5 px rule at opacity 0.30.

The motif changes jobs: incoming particles in 01; a pipeline traveler in 02; an emphasis underline in 03; the large refracted ribbon in 04; a baseline and changed-token highlight in 05; the source ribbon in 06; a turntable ellipse in 07; a race rail in 08; a briefly visible current beneath the final sculpture in 09. Do not draw the default ribbon behind every scene.

## 3. Deterministic rendering contract

All positions, colors, media frames, and pulse amplitudes are functions of absolute scene time plus immutable prepared data. `prepare!` may cache glyph outlines, masks, particle targets, meshes, decoded media, benchmark logs, and the generated score. `view(t)` never advances a simulation from the previously rendered frame.

Use scene seed `7100 + scene_number`. For particle index `i` and random channel `c`, use this unsigned 32-bit hash; multiplication wraps to 32 bits:

```text
x = seed XOR ((i + 1) * 0x9E3779B1) XOR ((c + 1) * 0x85EBCA6B)
x = (x XOR (x >> 16)) * 0x7FEB352D
x = (x XOR (x >> 15)) * 0x846CA68B
x = x XOR (x >> 16)
h(i,c) = unsigned(x) / 4294967296
```

`>>` means logical shift. Every random attribute gets its own channel. Geometry is prepared once; rendering must not consume a mutable random-number generator.

For a particle path, evaluate a cubic Bézier using an eased `u` and fixed control points. Any turbulence is multiplied by `(1−u)^2`, so it vanishes when the particle reaches its target. A direct seek, reverse evaluation, and sequential rendering must produce the same frame.

## 4. Storyboard and scene timelines

## 01 — Intro

**Global:** 0–6,000 ms. **Duration:** 6,000 ms. **Background:** Ink.

**Exact copy:** `nippo` · `Motion, written.` · `nippo / motion in code`

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | `(0,0,1920,1080)` | Ink |
| 5 | Blue ambient field | Ellipse center `(360,500)`, radii `(640,480)` | Blue radial falloff, peak opacity 0.05 |
| 10 | Thread | Default path | Blue → White → lime |
| 19 | Solid wordmark underlay | `(432,344,1200,336)` | Same color gradient, opacity 0→0.38 |
| 20 | Particle wordmark | Same logo bounds; exactly 3,000 target particles | Crisp dots, restrained depth |
| 30 | Top label | `(144,96,1000,32)` | Label, White |
| 30 | Tagline | `(144,856,1000,52)` | Body, White |

Create targets by accepting successive base-2/base-3 Halton points inside the wordmark's fill mask, starting at index 1, until exactly 3,000 points have been accepted. The lowercase wordmark's tight outlined bounds are normalized to the table rectangle. Use the same prepared mask for the underlay and the sweep.

For particle `i`, destination is `Q`. Delay is `d=600h(i,0)` ms, travel duration 1800 ms. Start `P0=(-240+600h(i,1),160+760h(i,2))`; controls `P1=(400+180h(i,3),120+840h(i,4))`, `P2=(Qx−240,Qy+120sin(2πh(i,5)))`. Radius is `1.2+1.6h(i,6)` px. Color depends on `Qx`, using the wordmark gradient. Add `44(1−u)^2 × (sin(6πτ+2πh(i,7)), cos(4πτ+2πh(i,8)))` px, where `τ` is local time in seconds and `u` is the eased path parameter. All particles are settled by 2400 ms.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Top label | opacity 0→1 | 0 | 500 | Enter |
| Particles | opacity 0→1 | 0 | 500 | Enter |
| Particle i | position P0→Q along defined path | `600h(i,0)` | 1800 | Enter |
| Underlay | opacity 0→0.38 | 1800 | 700 | Move |
| Wordmark sweep | x −240→2160; 48 px bright strip within glyph mask | 2500 | 700 | Linear |
| Sweep intensity | 0→0.35→0 | 2500 / 2700 | 200 / 500 | Enter / Exit |
| Tagline | opacity 0→1; y offset +24→0 | 3000 | 500 | Enter |
| Settled picture | hold | 3500 | 2100 | — |
| Thirty particles with lowest indices | cubic path with controls `Q`, `(Qx+96,Qy−96)`, `(420,424)`, `(240,424)` | 5600 | 400 | Move |

**Transition:** A hard cut at 6000 ms. The peeled cluster becomes the pipeline traveler at the same screen location. No extra transition duration.

**Why:** The opening makes the central idea tangible: many precise instructions become one readable, finished form.

## 02 — How it works

**Global:** 6,000–14,000 ms. **Duration:** 8,000 ms. **Background:** Ink.

**Exact copy:**

```text
hd decides.
native executes.

prepare! → view(t) → resolve → GPU → encode

view(t):
  x = 48 + 224*t
  y = 90 - 48*sin(π*t)

schematic · t in seconds
0.00 s    0.25 s    0.50 s    0.75 s    1.00 s
```

The snippet is explicitly **schematic display code**. Its equations define the five previews exactly. It is not presented as verified compilable hd or as a claim about the public nippo API. A project-owner-supplied compiling excerpt can replace the literal text while retaining the layout.

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Ink |
| 10 | Pipeline rail | x 240→1644, y 424 | 1.5 px White at 0.20 opacity |
| 20 | Traveler | Radius 5 px; starts `(240,424)` | Lime, 6 px local glow |
| 30 | Headline, two lines | `(144,96,1632,208)` | Headline, White |
| 30 | Five stage labels | Centers x `240,564,888,1212,1644`; y 368; each box 192×32 | Label; GPU lime, others White |
| 30 | Code block | `(144,536,1000,132)` | Code; names White, values Blue |
| 30 | Schematic label | `(1248,536,528,32)` | Label, Muted on ink |
| 20 | Five sampled viewports | x `144,480,816,1152,1488`, y 744, size 288×162 | Ink raised; square corners; no card chrome |
| 30 | Five time labels | Same x positions, y 936, width 288, height 32 | Label, centered, White |

Each preview is a uniform 0.9-scale view of a canonical 320×180 scene. For `t` in seconds, draw a circle of radius 20 at `x=48+224t`, `y=90−48sin(πt)`. Draw the complete trajectory as a 1 px blue stroke at opacity 0.20. Render the circle in lime. Evaluate this exact same function at `[0,0.25,0.5,0.75,1]`; only the time input changes. Positions before the 0.9 scale are `(48,90)`, `(104,56.0589)`, `(160,42)`, `(216,56.0589)`, `(272,90)`.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Headline | default entrance | 0 | 500 | Enter |
| Stage j, j=0…4 | opacity 0→1; y offset +16→0 | `600+200j` | 300 | Enter |
| Rail | revealed length 0→1404 px | 600 | 1400 | Linear |
| Traveler | x 240→1644 | 1000 | 2000 | Linear |
| Code and schematic label | opacity 0→1; y offset +24→0 | 2600 | 500 | Enter |
| Preview j and its label | opacity 0→1; y offset +16→0 | `3400+100j` | 300 | Enter |
| Preview j underline | 2 px underline opacity 0→1→0 | `4500+400j` | 400 | 100 ms in / 300 ms out |
| Complete composition | hold | 6500 | 1300 | — |
| Traveler / rail | opacity to 0 | 7800 | 200 | Exit |

**Transition:** Cut to Paper at 8000 ms; the next headline shares the same left margin. No slide deck movement or camera pan.

**Why:** One path and five actual samples explain execution and determinism without turning the frame into an architecture dashboard.

## 03 — Text

**Global:** 14,000–20,000 ms. **Duration:** 6,000 ms. **Background:** Paper.

**Exact copy, first state:** `Every frame` / `is a function of time`

**Exact copy, second state:** `Every pixel` / `is a shader away`

### Composition

| Layer | Element | Position / box | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Paper |
| 30 | Chapter label | `(144,96,500,32)`; `TEXT` | Label, Muted on paper |
| 30 | Every | `(144,328,304,128)` | Text-scene override, Ink |
| 30 | frame → pixel | `(464,328,384,128)` | Same |
| 30 | is | `(144,456,94,128)` | Same |
| 30 | a | `(260,456,72,128)` | Same |
| 30 | function → shader | `(356,456,464,128)` | Same; final shader has material fill |
| 30 | of | `(808,456,112,128)` | Same, first state only |
| 30 | time | `(948,456,288,128)` | Same, first state only |
| 30 | away | `(740,456,360,128)` | Same, second state only |
| 10 | Emphasis rule | `(356,592,420,3)` → width 353 | Blue at 0.50 opacity |

Use the listed word positions rather than automatic paragraph spacing. Actual glyphs retain their natural widths within those boxes. The unchanged words remain exactly fixed. Treat `of time` as one outgoing mask when morphing it to `away`.

Morph replacement words using signed-distance masks at the same pixel scale: `d(u)=(1−u)d_old+u d_new`, then anti-alias the fill over a 1 px distance band. Evaluate each mask in its final canvas coordinates; this allows `of time` to contract into the `away` location. Use Move for `u`. Once settled, fill `shader` with the blue/White/lime field `mix(blue,lime,0.5+0.5sin(0.008x−1.2τ))`, clipped strictly to its glyphs; White may appear only as a narrow 0.08-wide highlight around the field's midpoint.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| TEXT label | opacity 0→1 | 0 | 300 | Enter |
| Word j in reading order, j=0…6 | opacity 0→1; y offset +32→0 | `200+100j` | 400 | Enter |
| Emphasis rule | width 0→420 | 1500 | 500 | Enter |
| function | scale 1→1.025→1 around its center | 2000 / 2200 | 200 / 200 | Enter / Move |
| Replacement masks | first sentence→second sentence | 2800 | 1100 | Move |
| Rule | width 420→353 | 2800 | 1100 | Move |
| Shader fill | field phase advances by formula | 3900 | 1900 | Linear time |
| Shader-only RGB channels | x offsets 0→±8 px; blur 0→4 px; opacity 1→0 | 5800 | 200 | Exit |
| Remaining type | opacity 1→0 | 5800 | 200 | Exit |

**Transition:** A 200 ms localized prism exit followed by the cut to Ink. It is an outgoing treatment; Scene 04 starts at its own t=0.

**Why:** An anchored sentence makes the morph understandable, and containing the moving shader inside one word gives the visual effect a clear purpose.

## 04 — Surfaces and sound

**Global:** 20,000–26,000 ms. **Duration:** 6,000 ms. **Background:** Ink.

**Exact copy:** `Light has texture.` · `Motion has rhythm.` · `120 BPM / GENERATED SCORE`

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Ink |
| 10 | Animated ribbon | Full-canvas shader; centerline defined below | Blue→White→lime, soft edges |
| 19 | Glass shadow | Card bounds offset `(0,16)` | Black, 0.25 opacity, sigma 18 |
| 20 | Glass panel | `(696,248,1080,552)`, radius 32 | Frosted blur, refraction, bevel |
| 25 | Twelve beat bars | x `800+72j`, j=0…11, baseline y 704, width 8 | Blue→lime, radius 4 |
| 30 | Headline | `(144,120,1632,104)` | Headline, White |
| 30 | Score label | `(744,288,900,32)` | Label, White at 0.80 |
| 30 | Bottom line | `(144,896,1400,52)` | Body, White |
| 80 | Film-burn mask | Full canvas | Paper, with a restrained lime edge |

For horizontal coordinate `q=x/1920` and time `τ=t/1000`, ribbon center y is `700−260q+90sin(2πq−0.8τ)`. Half-width is `110+70sin²(πq)`. Its cross-section opacity is `0.55exp(−(distance/half_width)^2)`. Keep the ribbon fully animated behind the glass and in the unoccluded area, so the refraction is legible.

Glass: sample the already-composited background through a Gaussian blur of `18+4P` px. Add a normal-directed refraction displacement of `(8+4P)exp(−abs(d)/12)` px, where `d` is the rounded rectangle's signed-distance field and its normalized gradient gives the edge normal. Interior tint is White at opacity 0.06; 2 px edge stroke has opacity `0.18+0.18P`; a 1 px top-left bevel is White at opacity 0.35. Shadow and bevel are clipped to the panel silhouette as appropriate. The card's scale is `1+0.012P` around its center after its entrance.

Let `Δ` be milliseconds since the most recent kick. Use `P=clamp((1−exp(−Δ/8))exp(−Δ/110)/0.766,0,1)`. Beat-bar j has height `16+(30+42h(j,0))P`, with a fixed prepared hash. No microphone, FFT, or previous frame is needed.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Headline | default entrance | 0 | 500 | Enter |
| Glass | opacity 0→1; y offset +48→0; base scale 0.94→1 | 0 | 800 | Enter |
| Ribbon | continuous phase from formula | 0 | 6000 | Linear time |
| Score label and bars | opacity 0→1 | 800 | 400 | Enter |
| Bottom line | default entrance | 1200 | 500 | Enter |
| Glass / bars | pulse from P at kicks every 500 ms | 0 | 5600 | Analytic envelope |
| Ribbon intensity | multiplier 1→1.25→1 | 2500 / 3000 | 500 / 500 | Move / Move |
| Film burn | Paper disk radius 0→2300 at center `(1840,540)` | 5600 | 400 | Enter |

The burn has a 160 px feather and a 20 px lime rim at opacity 0.12. It covers the frame by the cut. This is the only film-burn transition.

**Transition:** The outgoing burn resolves to Paper at 6000 ms; Scene 05 begins on that same color.

**Why:** One large transparent surface makes blur, refraction, and musical synchronization visible as one coherent material event.

## 05 — Data

**Global:** 26,000–32,000 ms. **Duration:** 6,000 ms. **Background:** Paper.

**Exact headline:** `Make change visible.`

This scene has three consecutive states in the same area. Keep the headline fixed. Remove each demonstration before the next takes over.

### Composition

| Layer | Element | Box / geometry | Style / interval |
|---:|---|---|---|
| 0 | Background | Full canvas | Paper |
| 30 | Headline | `(144,96,1632,104)` | Headline, Ink; full scene |
| 10 | Chart baseline | `(144,800)` → `(1120,800)` | 2 px Rule on paper; 0–2000 |
| 20 | Seven bars | x `144+144j`, width 88, bottom y 800 | Blue; last bar lime; 0–2000 |
| 30 | Counter | `(1248,456,528,192)` | Display, Ink; 0–2000 |
| 30 | Counter label | `(1248,680,528,32)`; `SAMPLE VALUES` | Label, Muted on paper; 0–2000 |
| 30 | Code label | `(144,296,1000,32)`; `CODE / SCHEMATIC` | Label, Muted on paper; 2000–4000 |
| 30 | Three code key tokens | x 420; y 400,456,512 | Data-code override, Ink |
| 30 | Three code value tokens | x 736; y 400,456,512 | Same; changing value uses Blue→Ink |
| 10 | Changed-token highlights | Value ink bounds expanded by 8 px | Lime, opacity 0.15, radius 4 |
| 20 | Formula | Centered inside `(432,376,1056,208)` | Typst, Ink; 4000–6000 |

**Chart fixture:** Values `[18,32,46,64,83,104,128]`. Bar heights in pixels are `[54,96,138,192,249,312,384]`. These are deliberate sample values, not product measurements. The counter runs `0→128` and reports the final value, not the sum of all bars.

**Code fixture:** Preserve the key tokens at their anchors. Morph only the values:

| Key | Before | After |
|---|---|---|
| `duration:` | `1.0` | `0.6` |
| `ease:` | `linear` | `smooth` |
| `color:` | `blue` | `lime` |

This is explicitly schematic display code. Token replacement uses the same signed-distance interpolation as Scene 03. The keys remain sharp and stationary. The before and after versions are successive states, not side-by-side panels.

**Formula:** Display `e^{iπ}+1=0`. Typst source: `$ e^(i pi) + 1 = 0 $`. Use the renderer's bundled math font, rasterize or outline once, and fit uniformly inside the given box at a nominal 160 px size. Preserve mathematical spacing and the imaginary unit's typographic distinction; no hand-placed superscripts.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Headline | opacity 0→1; y offset +16→0 | 0 | 300 | Enter |
| Bar j | height 0→specified height | `100+100j` | 700 | Enter |
| Counter | integer `round(128×E(u))` | 100 | 1300 | Enter |
| Baseline / label | opacity 0→1 | 100 | 300 | Enter |
| Finished chart | hold | 1400 | 300 | — |
| Bars / counter / label | bars scaleY 1→0; text opacity 1→0 | 1700 | 300 | Exit |
| Code before-state | opacity 0→1 | 2000 | 200 | Enter |
| Before-state | hold | 2200 | 300 | — |
| Value j | old glyph mask→new glyph mask | `2500+100j` | 500 | Move |
| Value highlight j | opacity 0→0.15→0 | `2500+100j` | 800 | 200 ms in / 600 ms out |
| After-state | hold | 3200 | 500 | — |
| Code group | opacity 1→0; y offset 0→−16 | 3700 | 300 | Exit |
| Formula | opacity 0→1; scale 0.96→1 | 4000 | 400 | Enter |
| Formula | fully readable hold | 4400 | 1600 | — |

**Transition:** Clean cut to Ink at 6000 ms. Do not dissolve the formula into video noise; its final hold stays sharp.

**Why:** Chart, code, and mathematics share a single stage, so the viewer sees changes becoming visible rather than a list of unrelated widgets.

## 06 — Footage

**Global:** 32,000–36,000 ms. **Duration:** 4,000 ms. **Background:** Ink.

**Exact copy:** `One source. Three clocks.` · `1×` · `0.5×` · `−1×`

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Ink |
| 30 | Headline | `(144,120,1632,104)` | Headline, White |
| 20 | Forward video | `(144,360,528,297)` | Borderless, no corner radius |
| 20 | Half-speed video | `(696,360,528,297)` | Same source |
| 20 | Reverse video | `(1248,360,528,297)` | Same source |
| 30 | Rate labels | x 144 / 696 / 1248; y 704; boxes 528×52 | Body, centered, White |
| 30 | Source time readouts | Same x, y 776; boxes 528×32 | Label, centered, Muted on ink |

### Exact media asset and clocks

Generate one silent 1920×1080, 30 fps, 120-frame, 4-second clip from permitted vector/shader primitives. Suggested production asset name: `source_motion.mp4`, H.264 with every frame independently decodable. It contains the blue-to-lime ribbon from Scene 04 plus one White bead. For source frame `k`, set `θ=2πk/120`; bead center is `(960+620sinθ,540−180cosθ)`, radius 28. Use ribbon centerline `y=540+180sin(2πx/1920−θ)`. All other source appearance is identical across the three decodes. Frame 120 is omitted because it duplicates frame 0.

For local output frame `f=0…119`, use:

```text
forward_frame = f
half_frame    = floor(f / 2)
reverse_frame = (120 - f) modulo 120
```

This deliberate cyclic source starts all three panels on frame 0; the reverse panel then goes to frame 119. Decode from the one shared file, not three separately rendered substitutes. Use nearest source-frame sampling, no optical interpolation. Readouts show the selected **source** timestamp in `ss.mmm`, computed from `k×1000/30`; the reverse clock therefore wraps from `00.000` to `03.967`, which is correct for this cyclic example. Rate labels make the direction explicit.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Videos | visible and playing from the first frame | 0 | 4000 | Exact frame mappings |
| Headline | default entrance | 0 | 400 | Enter |
| Rate labels and clocks | opacity 0→1 | 400 | 300 | Enter |
| Layout | hold while media advances | 700 | 3300 | — |

**Transition:** Cut on the beat. The bead's movement prepares the eye for the bottle's turntable. No independent card exits.

**Why:** Identical source imagery makes speed and direction readable immediately; a synthetic clip keeps the film inside the renderer's stated capabilities.

## 07 — Depth

**Global:** 36,000–42,000 ms. **Duration:** 6,000 ms. **Background:** Ink.

**Exact copy:** `Give ideas` / `dimension.` · `3D, on the same timeline.` · bottle label `nippo`

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Ink |
| 10 | Turntable thread | Ellipse center `(1386,916)`, radii `(310,44)` | 1.5 px Blue at 0.35 opacity |
| 15 | Ground shadow | Ellipse center `(1386,916)`, size 432×44 | Black 0.35, sigma 18 |
| 20 | Lathed bottle | Projected approximate ink bounds `(1207,178,358,738)` | Opaque mineral-blue satin |
| 21 | Projected label | Attached to bottle, normalized height 0.33–0.57 | Paper; Ink brand artwork |
| 30 | Headline, two lines | `(144,288,804,208)` | Headline, White |
| 30 | Supporting line | `(144,552,804,104)` | Body, White; one line |

The supporting line is 27 characters and must fit without forced stretching. Use the pinned Figtree metrics; its box includes spare line height but does not request a second line.

### Mesh and camera

Revolve the following `(radius,height)` profile around the y axis with **96 radial segments**. Use straight interpolation between adjacent profile points and smooth radial normals. Add a bevel ring where two profile segments meet at a visible hard edge.

```text
(0.000,0.000), (0.200,0.000), (0.230,0.025),
(0.240,0.080), (0.240,0.600), (0.220,0.700),
(0.170,0.780), (0.120,0.830), (0.120,0.910),
(0.135,0.915), (0.135,0.990), (0.000,0.990)
```

Orthographic camera looks along −z with no elevation; vertical span is 1.45 world units. Model base projects to `(1386,916)`. Scale is `1080/1.45` pixels per world unit. Material is opaque Blue, ambient 0.14, diffuse weight 0.65, specular weight 0.35, shininess exponent 48. Key direction is normalized `(-0.5,0.7,0.6)`, White, intensity 1.0; fill intensity 0.18; back-right rim is lime at intensity 0.50. Use simple diffuse/specular lighting, not transparent liquid or environment-map reflections.

The label must visibly rotate with the bottle. The constant-radius body allows a custom screen-space cylindrical projection without assuming a general imported texture/PBR system. At label height, compute `φ=asin(clamp((screen_x−1386)/(0.24×1080/1.45),−1,1))`. Let `λ=wrap_to_pi(φ−yaw)`. Show the Paper label only when `abs(λ)≤55°` and body height is 0.33…0.57. Use `u=λ/110°+0.5`, `v=1−(height−0.33)/0.24` to sample a prepared vector label whose origin is top-left. Clip to the front visible bottle body and shade with its surface normal. For the object's entrance, subtract its current screen translation before this calculation.

Prepare the label as Paper with centered outlined `nippo`, Figtree ExtraBold, fitting a 220×64 reference rectangle within a 320×160 label canvas. It is an artwork mask, not a floating caption.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Headline | default entrance | 0 | 500 | Enter |
| Bottle + label + shadow | opacity 0→1; x offset +96→0 | 0 | 800 | Enter |
| Bottle yaw | −28°→332°, one complete turn | 400 | 5000 | Move |
| Supporting line | default entrance | 500 | 400 | Enter |
| Turntable ellipse | opacity 0→0.35 | 600 | 600 | Enter |
| Bottle-only light sweep | x across bottle bounds; intensity 0→0.20→0 | 3000 | 400 | Linear position |
| Bottle | hold final front-biased pose | 5400 | 600 | — |

**Transition:** Clean cut to Paper at 6000 ms. The benchmark's thin rails echo the turntable thread.

**Why:** A quiet product shot demonstrates tangible volume and surface attachment while giving the film a breath between the glass and finale peaks.

## 08 — Speed

**Global:** 42,000–50,000 ms. **Duration:** 8,000 ms. **Background:** Paper.

**Exact fixed copy:** `Same film. Less waiting.` · `nippo` · `Remotion` · `measured speedup`

All quantities are data bindings. **There are no claimed benchmark results in this design.** The visual layout accommodates a 2×–6× result without changing type size. Show `R×`, `— s`, and `—` in an unmeasured design preview. Never publish those placeholders as measurements.

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Paper |
| 30 | Opening headline | `(144,96,1632,104)` | Headline, Ink; removed before ratio |
| 30 | nippo / Remotion names | `(144,376,240,52)` / `(144,568,240,52)` | Body, Ink |
| 10 | Empty rails | `(420,416,1008,8)` / `(420,608,1008,8)` | Rule on paper, radius 4 |
| 20 | Completed-frame fills | Same anchors, width determined by logs | nippo Lime; Remotion Blue |
| 30 | Completed-frame counts | `(1488,368,288,52)` / `(1488,560,288,52)` | JetBrains Mono 40, tabular, Ink |
| 30 | Total-frame labels | `(1488,424,288,32)` / `(1488,616,288,32)` | Label, `/ {N} frames` |
| 30 | Time and phase | `(420,456,1008,32)` / `(420,648,1008,32)` | Label, Muted on paper |
| 30 | Ratio result | `(144,104,552,192)` | Display, Ink; appears after 6500 |
| 30 | Result caption | `(744,208,1032,52)` | Body, Ink; `measured speedup` |
| 30 | Conditions footer | `(144,856,1632,96)` | Label, three explicit lines |

Footer template:

```text
1920×1080 · 30 fps · {N} frames · {codec and preset}
{CPU} · {GPU} · {threads} threads · {cache policy}
prepare + render + encode · {runs}-run median · shared replay clock
```

Use concise human-readable machine names; each footer line must fit its 1632 px box at 24 px. Do not truncate a material condition to fit: move optional detail to accompanying benchmark documentation. If the measured workload uses different dimensions/fps, update this footer to the actual test rather than retaining the master-film defaults.

### Benchmark data and replay rules

Inputs: `N`, end-to-end `T_nippo_ms`, `T_remotion_ms`, and monotonic completion logs for each renderer containing `{elapsed_ms, completed_frames, phase}`. The timer starts before preparation and stops only when the encoded output is complete. Use the same source composition, resolution, frame count, output codec/settings, hardware, and declared cache policy. Choose an odd run count; the median run for each renderer supplies both its time and its corresponding progress log.

Both lanes share one replay clock:

```text
T_slow = max(T_nippo_ms, T_remotion_ms)
m(t) = clamp((t - 1000) / 5000, 0, 1) * T_slow
C_i(t) = completed_frames from the last log sample with elapsed_ms <= m(t)
rail_width_i(t) = 1008 * C_i(t) / N
shown_elapsed_i(t) = min(m(t), T_i)
R = T_remotion_ms / T_nippo_ms
```

Before the first completion sample, count is zero and phase is the recorded initial phase. Counters are step functions from the actual log; do not interpolate imagined frame completions. When `C_i=N` but `m<T_i`, show **Encoding** if that is the recorded phase. A full rail does not trigger **Complete** until the actual end-to-end finish. Display elapsed seconds to two decimals, ratio to one decimal, but compute `R` from unrounded times.

When nippo is faster, it finishes on-screen at `1000+5000/R` ms: **3500 ms for 2×**, **1833.333 ms for 6×**. These are layout calculations, not benchmark claims. The slower run finishes at 6000 ms. If the real result is outside the expected range or Remotion is faster, show the actual result without clamping or changing the clock.

Frame counts require logs. If only final timings exist, gather the logs before implementing the requested race; do not manufacture counters from totals. A design-preview mode may show empty rails and placeholders throughout.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| Headline | default entrance | 0 | 400 | Enter |
| Lanes and footer | opacity 0→1 | 200 | 400 | Enter |
| Both recorded runs | shared clock 0→T_slow | 1000 | 5000 | Linear |
| A finishing lane | status becomes Complete; finish time locks | calculated finish | Immediate | Data event |
| Headline | opacity 1→0 | 6000 | 300 | Exit |
| Ratio and caption | opacity 0→1; y offset +24→0 | 6500 | 500 | Enter |
| Results | hold | 7000 | 1000 | — |

**Transition:** Cut on the crash at 8000 ms. No accelerating race bar or fictitious last-millisecond win is added for drama.

**Why:** Shared scale, recorded progress, and a quiet result give the performance claim visual authority while leaving room for the real numbers.

## 09 — Finale

**Global:** 50,000–58,000 ms. **Duration:** 8,000 ms. **Background:** Ink.

**Exact copy:**

```text
nippo / motion in code
NIPPO

Particles · Text morphs · Glass · Transitions · Charts
Code · Math · Footage · 3D · A score in code

Motion, written.
Written in hd. Rendered on the GPU.
```

The two feature lines belong to the sculpture hold. The final explanatory line belongs to the clean end card; these do not all appear simultaneously.

### Composition

| Layer | Element | Box / geometry | Style |
|---:|---|---|---|
| 0 | Background | Full canvas | Ink |
| 10 | Thread | Default path, reduced opacity 0.16 | Blue→White→lime |
| 20 | Extruded NIPPO | Resting allocation `(240,208,1440,480)` | White face, Blue sides, lime rim |
| 30 | Top label | `(144,96,1200,32)` | Label, White |
| 30 | Feature line 1 | `(144,728,1632,52)` | Body, White |
| 30 | Feature line 2 | `(144,784,1632,52)` | Body, White |
| 30 | Sculpture-phase tagline | `(144,900,1200,52)` | Body, White |
| 40 | Confetti | 48 seeded rectangles, near outer edges | 50% Blue / 30% White / 20% lime |
| 20 | Final flat NIPPO | `(144,280,1344,320)` | White, with a few retained edge particles |
| 30 | Final tagline | `(144,688,1400,52)` | Body, White |
| 30 | Final explanatory line | `(144,928,1632,32)` | Label, Muted on ink |

Build NIPPO from outlined Figtree (about 850, slanted), normalized to a front face 1344×320. Extrusion depth is 76 px; bevel width 8 px with two bevel segments inset into that silhouette. Use the same simple key/fill/rim lighting as Scene 07, with White front faces and Blue side faces. The orthographic camera has a fixed scale of 1 pixel per model unit. The pivot is the front face's center; its coordinates span x=−672…672, y=−160…160, z=0, with extrusion toward z=−76. Model y points up. Apply yaw around y, then pitch around x, then screen-clockwise roll; in column-vector notation use `Rz(−roll) Rx(pitch) Ry(yaw)`. Project with `screen_x=center_x+scale×x`, `screen_y=center_y−scale×y`. The table rectangle is a conservative allocation rather than an exact-fit camera target. During the swing, the full visible wordmark stays within `(192,144,1536,544)`, comfortably inside title safe. The apparent entrance is an edge-on rotation from a smaller pose, not a flight through the frame edge.

Swing keyframes, with screen-positive rotation clockwise:

| Local time | Projected center | Scale | Yaw | Pitch | Roll |
|---:|---|---:|---:|---:|---:|
| 0 | `(1190,360)` | 0.58 | −78° | +14° | −12° |
| 900 | `(944,424)` | 1.03 | +8° | −8° | +2° |
| 1400 | `(960,440)` | 1.00 | −10° | −6° | −4° |
| 4800 | `(960,440)` | 1.00 | −10° | −6° | −4° |
| 5600 | `(816,440)` | 1.00 | 0° | 0° | 0° |

Interpolate 0→900 with Enter, 900→1400 with Move, hold to 4800, then use Move to 5600. During 4800→5600, extrusion depth and bevel width become zero and the front face arrives at the exact final flat box. The final object is the original front face, not a different logo cross-faded over it.

Confetti piece i is born at `900+300h(i,0)` ms and lives 1400 ms. Alternate launch sides x=120 and x=1800; y=`216+240h(i,1)`. Horizontal velocity points inward with magnitude `80+80h(i,2)` px/s; vertical velocity is `−180+100h(i,3)` px/s; gravity is 260 px/s². Size is `(6+8h(i,4),3+3h(i,5))` px. Rotation is initial `2πh(i,6)` plus `(8h(i,7)−4)×age_seconds`. Alpha ramps in over 100 ms and out over the last 300 ms. All pieces have disappeared by 2600 ms. There is no continuous emitter.

### Motion timeline

| Element | Property: from → to | Start | Duration | Easing |
|---|---|---:|---:|---|
| NIPPO | edge-on pose→slight overshoot | 0 | 900 | Enter |
| NIPPO | overshoot→rest pose | 900 | 500 | Move |
| Top label | opacity 0→1 | 300 | 400 | Enter |
| Confetti | analytic flight and rotation | 900–1200 births | 1400 each | Ballistic formula |
| Feature line 1 | default entrance | 1600 | 400 | Enter |
| Feature line 2 | default entrance | 1700 | 400 | Enter |
| Sculpture-phase tagline | opacity 0→1 | 1800 | 400 | Enter |
| Sculpture and complete feature list | hold | 2200 | 2600 | — |
| Feature lines / old tagline | opacity 1→0 | 4800 | 400 | Exit |
| NIPPO | rest pose→flat final pose; depth 76→0 | 4800 | 800 | Move |
| Thread | opacity 0.16→0.02 | 4800 | 800 | Move |
| Final tagline / explanatory line | opacity 0→1; y offset +16→0 | 5200 | 400 | Enter |
| Final end card | exact still hold | 5600 | 2400 | — |

At 5600 ms, retain 24 fixed particles sampled from the upper-right edge of the final O, in a 64×64 region centered at `(1464,312)`. Radius 1.1–2.2 px, no bloom. Their positions are frozen for the final hold. They recall the opening without restarting it. Keep the top label visible. The last frame does not fade to black.

**Transition:** None after the end card. The encoded stream ends at 58,000 ms with the final brand composition still fully visible.

**Why:** The particle material has acquired weight and volume; removing the spectacle leaves a simple, durable brand image and a readable explanation.

## 5. Transitions and sound

### 5.1 Boundary schedule

| Cut into scene | Global cut, ms | Outgoing treatment | Riser window, global ms | Crash |
|---|---:|---|---|---|
| 02 | 6000 | Particle traveler match cut | 5000–6000 | At 6000 |
| 03 | 14000 | Cut from Ink to Paper | 13000–14000 | At 14000 |
| 04 | 20000 | Localized prism, 19800–20000 | 19000–20000 | At 20000 |
| 05 | 26000 | Paper burn, 25600–26000 | 25000–26000 | At 26000 |
| 06 | 32000 | Cut to Ink | 31000–32000 | At 32000 |
| 07 | 36000 | Cut; directional continuity | 35000–36000 | At 36000 |
| 08 | 42000 | Cut to Paper | 41000–42000 | At 42000 |
| 09 | 50000 | Cut on the largest crash | 49000–50000 | At 50000 |

These are six simple cuts / match cuts and two conspicuous transitions. Page curl and whip pan are deliberately absent from this treatment; they would add visual metaphors without helping the film's particle-to-form progression.

### 5.2 Generated score

Render one deterministic **48 kHz stereo score**, exactly **2,784,000 samples**, then mux it with the silent picture. The renderer's drawing list does not by itself establish live audio synthesis; the production workflow supplies the score as prepared audio. No runtime audio analysis is required. Use the same immutable event list for score generation and visual pulses.

Musical direction: restrained D minor, rounded sub/kick, glassy plucked tones, a low sustained pad, brief filtered-noise risers, and short crashes. Avoid a constant aggressive hi-hat or cinematic trailer percussion.

- Tempo is 120 BPM, 4/4, with a kick at `500k` ms for `k=0…115`.
- Pad chord changes every two bars / 4000 ms, cycling these MIDI-note sets: `[50,53,57,64]`, `[46,50,53,57]`, `[53,57,60,67]`, `[48,52,55,62]`. At global 50,000 ms, resolve to `[50,53,57,64]` and hold through the ending.
- Convert MIDI note m to Hz with `440×2^((m−69)/12)`. Pad attack 500 ms, release 800 ms; crossfade adjacent chords over 400 ms. Keep the pad approximately 12 dB below the kick's peak.
- On beat subdivisions, use a four-note pluck pattern from the current chord: indices `[0,2,1,3]` at offsets `[0,750,1000,1750]` ms in each bar. Attack 5 ms, exponential release 350 ms. Audio is sample accurate; do not snap these events to video frames.
- A kick can be synthesized from `f(a)=48+64exp(−a/0.025)` Hz and amplitude `0.45exp(−a/0.12)` with an 8 ms attack and a 450 ms cutoff, where a is seconds since the event. Integrate frequency analytically for phase: `2π[48a+1.6(1−exp(−a/0.025))]`.
- Each listed cut gets a 1000 ms seeded-noise riser: high-pass center sweeps 300→9000 Hz and gain −36→−18 dB. A high-passed noise crash at the cut has a 10 ms attack and 450 ms exponential decay. Keep the crash into the finale 3 dB above the other crashes.
- Scene 04 exposes the kick envelope visually through the glass and bars. Other scenes synchronize entrances and cuts without making all their text pulse.
- Over 57,500–58,000 ms, fade the full mix to silence. Deliver with a target around −16 LUFS integrated and ≤−1 dBTP; measure and adjust the actual render.

The score event table is authored in code and prepared alongside the visual assets, which supports the finale's `A score in code` feature. This is a production design, not a claim that an unverified sound API already exists in nippo.

## 6. Implementation handoff

### Prepared assets

1. Pinned Figtree, Inter and JetBrains Mono files; outlined lowercase and uppercase wordmarks.
2. Scene 01 glyph mask and exactly 3,000 immutable target/path records.
3. The shared shader fields, rounded-rectangle SDF, and word-morph distance masks.
4. Typst equation outlines.
5. One generated 120-frame source video for all three footage panels.
6. Lathed bottle mesh, vector label mask, and extruded wordmark mesh.
7. Deterministic score event list and 58-second stereo audio render.
8. Real benchmark inputs and logs, when available; keep an explicit unmeasured preview mode until then.

### Checks that determine acceptance

- Export exactly 1920×1080 at 30 fps with 1740 output frames and 58 seconds of presentation time.
- Scene boundaries are frames 180, 420, 600, 780, 960, 1080, 1260, and 1500; all align with musical bars.
- All visible ordinary text stays inside the 5% safe area. Inspect the widest headline, both finale feature lines, code tokens, and the longest benchmark conditions.
- No frame contains four simultaneous type sizes; specifically inspect the benchmark result handoff and Scene 05 state changes.
- Directly seek to intro 2300 ms, glass 3333.333 ms, bottle 2700 ms, and finale 1200 ms; compare with sequential rendering at those exact sample times. The results must match.
- Confirm the five Scene 02 samples use the same function and camera with only t changed.
- Confirm the three Scene 06 panels read the same file and use the specified source-frame indices, including the reverse wrap at the start.
- Confirm bottle artwork occludes and wraps with rotation instead of floating over the front of the model.
- Confirm Scene 08 uses real timestamped progress, a shared replay clock, and end-to-end finish times including encoding. Do not substitute design-preview placeholders in a published performance claim.
- Inspect Scene 05 at 1500, 3400, and 5000 ms: each should have one clear focal demonstration.
- Inspect the final end card at global 56,000 ms and 57,966.667 ms: both must be clean, readable, and stable.

## 7. If the original durations must be retained

The alternative edit is **62,800 ms / 1884 frames**. Its original scene starts are `0,6500,15100,21700,28300,35100,39600,46200,54800` ms. It cannot preserve the requirement that every scene start on a 120 BPM 4/4 bar line. Use this only as a separately approved editorial variant. The 58-second master above is the complete, internally consistent production specification.
