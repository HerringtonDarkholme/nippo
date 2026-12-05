# motion: design

> This describes the current proof of concept. The design being built is
> [docs/vnext-design.md](docs/vnext-design.md).

Videos written as hd programs: each frame is a pure function of time. The
tool is meant for AI to write and check videos, and for people to review
them.

## Goals

1. **The video is code, and the code is pure.** A composition's view has no
   `$` row: it can't read the clock, files or randomness. So any frame
   renders the same way every time, alone and in any order. The compiler
   enforces this; it isn't a rule to follow.
2. **hd decides everything, native code only binds.** Scene, layout, motion,
   text layout, encoder settings and file I/O are hd. The native library
   binds only what hd can't reach: the GPU, the font shaper and the
   encoder process.
3. **Every stage is testable without a GPU.** Each native capability is its
   own trait with a fake, and the stage between scene and pixels is plain
   data that can be compared and saved as a snapshot.
4. **An AI can check its own work.** It writes a composition, runs
   `hd check` (diagnostics in JSON), renders stills or a contact sheet,
   looks at them, then renders the video.

Out of scope for now: interactive preview, 3D, effects that read pixels back
(blur filters other than shadows), and full-shaping scripts beyond what the
native shaper gives a single line.

## Pipeline

```
 Composition.view(Frame)        pure      what to show: a tree of Nodes with layout and timing
        │
        ▼
 resolve(node, Shaper)          $ Shaper  measures text, lays boxes out, applies transforms
        │
        ▼
 DisplayList                    data      flat draw ops in pixels: fill, stroke, glyphs, layers
        │                                 (Eq, comparable, saved as test snapshots)
        ▼
 Canvas.draw(encoded list)      $ Canvas  one native call a frame: Vello draws it on the GPU
        │
        ▼
 Encoder                        $ Encoder ffmpeg in a native thread; hd writes the result file
```

Each arrow is one function. Only the last two cross into native code.

## Modules

All in this one package, at the repo root.

| Module | Row | Holds |
|---|---|---|
| `time` | none | `Frame`, `Clip`, `series`, `parallel`, transitions: when things show |
| `motion` | none | easing, `tween`, `keyframes`, `Spring`, `mix` for numbers, colors, points |
| `geom` | none | `Point`, `Size`, `Rect`, `Affine`, `Outline` (Bézier paths and their bounds), trimming |
| `style` | none | `Color`, `hex`, `Paint` (solid, linear and radial gradients) |
| `scene` | none | `Node`: the tree a view returns, and its builders and modifiers |
| `layout` | none | box layout as arithmetic on sizes: `Flex`, `Item`, `arrange`, `Align`, `Insets` |
| `text` | none | line breaking, alignment, reveal and colored spans, on glyphs the shaper gave |
| `code` | none | hd syntax highlighting, and `code(...)`: a block of lines that types on and focuses |
| `display` | none | `DisplayList`, `DrawOp`, and how they encode into numbers for the canvas |
| `resolve` | `$ Shaper` | Node tree → `DisplayList`: measures boxes with real text metrics, runs layout, pivots paint, sizes images |
| `lint` | none | checks on a display list: text off the frame, blank frames |
| `native` | — | the three `@host` traits: `Shaper`, `Canvas`, `Encoder` |
| `render` | `$ Canvas + Encoder + Shaper + FsRead + FsWrite` | the frame loop, stills, contact sheets, lint runs, assets, the audio graph |
| `videos` | none | the registry, and the compositions themselves: `videos.intro`, `videos.derivative` |
| `main` | everything | the CLI |

Dependency order, no cycles: `motion`, `geom` → `layout` → `style` →
`scene` → `time`, `text`, `code` → `display` → `lint`, `resolve` → `render`
→ `videos` → `main`.
`scene` holds layout's settings in its nodes, and `time` comes after `scene`
because transitions wrap nodes.

## Time: clips instead of `when` + `shift`

A scene used to need its start twice, once in `within` and once in `shift`.
A clip says only its length, and `series` computes the starts:

```hd
pub fn composition() -> Composition:
    Composition::series(
        [
            clip(90, title, exit=.Fade(20)),
            clip(225, plot, overlap=15, exit=.Fade(15)),   # starts 15 frames before the title ends
            clip(65, outro, overlap=5),
        ],
        background=hex(INK),
    )
```

- `Clip { frames, view: fn(Frame) -> Node, overlap, enter, exit }`. The
  view sees its own `Frame`, counting from 0 with `count` set to its length.
- `series(f, clips)` places clips one after another, each starting
  `overlap` frames before the previous one ends. Later clips draw on top.
  `parallel(f, [at(from, clip), ...])` plays clips from their own starts.
- A transition (`Cut`, `Fade(frames)`, `Slide(direction, frames,
  distance)`) applies opacity or a transform over a clip's first or last
  frames. A fade out reaches 0 on the clip's last frame.
- `Composition::series` sets the length to where the last clip ends, so
  there's no total to keep in sync by hand.
- Inside a clip, `f.tween`, `f.keyframes`, `f.spring` and
  `f.spring_at(frame, spring)` time things from the clip's own frame 0.

## Scene and layout

A `Node` is a value: a builder makes one, a modifier returns a new one.

```hd
column(gap=24, align=.Center, [
    text("What is a derivative?", size=96, weight=800),
    text("the slope of a curve, at one point", size=40, color=muted, reveal=f.tween(18, 55, 0, 1)),
])
    .center_in(1920, 1080)          # layout: where the box sits
    .scale(0.6 + 0.4 * pop)         # paint: about the box's own center, as in CSS
    .opacity(pop)
```

- **Every node has a box**, in its own coordinates: a shape's bounds
  (stroke included), a label's lines, a group's children together. A
  label's box is the same at every `reveal`, so typing text on doesn't
  move its neighbours.
- **Layout and paint are separate.** Layout (`row`, `column`, `stack`,
  `canvas`, `.pad`, `.grow`, `spacer`, `.center_in`, with `gap`, `align`,
  `justify`, `stretch`, `width` / `height`) decides boxes. Paint
  (`opacity`, `translate`, `scale`, `rotate`) moves pixels after layout and
  never moves neighbours.
- **Transforms pivot on the box's center.** `scale` and `rotate` without
  `about` go in a group marked `centered`, and `resolve` turns them about
  the center of the group's box. `about=` and `.transform` use (0, 0), as
  before. Translations move the same about any point, so they fold into
  either kind of group.
- **The layout algorithm** is a single pass per axis, like a reduced
  flexbox: children's sizes, then `grow` shares out the room over, then
  `align` / `justify` place them. A container fills the slot its parent
  gives it, so `stretch` and `grow` reach nested rows and columns. Explainers
  don't need wrapping grids, so they're left out.
- **`Empty` children take no slot**, so a clip that isn't showing leaves no
  gap in a column.
- **Free placement still works:** a `canvas(w, h, [...])` node places its
  children by their own coordinates, for plots and diagrams, and is laid
  out as a `w` by `h` box. Nodes outside any layout keep their coordinates.

`layout` is pure arithmetic on sizes (`arrange(flex, items, given)`), and
knows nothing of nodes. `resolve` measures nodes, with the real shaper for
text, and moves each child's box onto its slot. Layout is tested on sizes;
the measuring is tested with the fake shaper.

## The display list

```hd
pub enum DrawOp:
    Fill(outline: Outline, paint: Paint, transform: Affine)
    Stroke(outline: Outline, width: f64, paint: Paint, transform: Affine)
    Glyphs(font: u32, size: f64, glyphs: List[f32], color: Color, transform: Affine)
    Shadow(rect: Rect, radius: f64, blur: f64, color: Color, transform: Affine)
    Image(id: u32, width: f64, height: f64, transform: Affine)
    PushLayer(opacity: f64)
    PushClip(outline: Outline, transform: Affine)
    PopLayer
```

- **One encoding, one call.** `encode(list)` packs the ops into one
  `List[f32]` buffer, which is crossed by a single `Canvas.draw` per frame.
  The layout of that buffer is documented in `display` and decoded in
  `native/provider/src/canvas.rs`.
- **Repeated frames are free.** If a frame's list equals the last one, the
  renderer tells the canvas to repeat the last frame and skips the GPU.
  The intro repeats 223 of its 1320 frames.
- **Testing:** golden tests compare display lists, not pixels. `lint`
  reads them too.

## The native boundary

Three `@host` traits, each with a fake for tests.

```hd
@host
pub trait Shaper:
    fn shape(&mut self, family: string, size: f32, weight: f32, text: string, out: &mut List[f32]) -> i32

@host
pub trait Canvas:
    fn open(&mut self, width: u32, height: u32, encoder: i32) -> i32
    fn draw(&mut self, list: &List[f32]) -> i32
    fn repeat(&mut self) -> i32
    fn flush(&mut self) -> i32
    fn image(&mut self, bytes: &List[u8], size: &mut List[f32]) -> i32

@host
pub trait Encoder:
    fn input(&mut self, bytes: &List[u8]) -> i32
    fn start(&mut self, args: string) -> i32
    fn finish!(&mut self) -> Result[List[u8], i32]
```

Rules for what goes native:

- **Native code takes no decisions.** It decodes, calls the library, and
  returns numbers. No defaults, no layout, no paths chosen. Even which
  encoder a canvas feeds is hd's call: `Encoder.start` returns a session,
  and hd opens the canvas with it.
- **Nothing native belongs to one program.** `hd test` runs several programs
  in one process, sharing the library. The font table is append-only and
  shared; encoders live in a table by session. A single global encoder
  slot let one test close another's ffmpeg, which the integration tests
  caught as a flaky failure.
- **Every file goes through hd.** hd reads and writes files under its
  capability grants and passes bytes: images to `Canvas.image`, audio to
  `Encoder.input`, the finished video back from `Encoder.finish!`. Native
  temporary files are the library's own business.
- **Pixels never enter hd.** They go from the GPU to the encoder inside the
  native library.
- **Pipelining:** `draw` submits its frame and then reads back the frame
  before it, through two readback buffers, so the GPU draws one frame while
  hd builds the next. A writer thread feeds ffmpeg through a short queue.
  `flush` reads back the last frame before the encoder finishes.

## Assets

A composition lists its images, by name and path:
`images: [Asset { name: "logo", path: "logo.png" }]`. `render` reads each
with `FsRead`, hands the bytes to `Canvas.image`, and gives the resolver a
table of `Picture { id, size }`. A view draws one with `image("logo",
width=200)`: a side left at 0 keeps the image's shape. The view stays pure
because it names images and never loads them. An unknown name is a
`ResolveError.NoImage`.

## Audio

Audio is declared on the composition, not built per frame:

```hd
Composition {
    ...,
    audio: [Track { path: "music.m4a", fade_out: 30 }, Track { path: "click.wav", at: 45, volume: 0.5 }],
}
```

hd turns the tracks into an ffmpeg filter graph (`adelay`, `volume`,
`afade`, `amix`), which a test checks as text. The mix ends in `apad` and
`atrim`, so the soundtrack is exactly as long as the video. An audio file
that is shorter gets silence, and a longer one is cut. Do not use
`-shortest`: when the audio ends first, ffmpeg stops reading frames and the
render fails. The bytes go in through
`Encoder.input`, and the arguments name them as `{inputN}`. `motion render
NAME --audio FILE` adds a track to any video, faded out over its last
second.

## The CLI, for people and AI

```
motion list                                        # videos, with size, fps, length
motion render NAME [--out x.mp4] [--crf 18] [--preset veryfast] [--audio FILE]
motion still NAME FRAME [--out x.png]
motion sheet NAME [--every 30] [--columns 4] [--out sheet.png]
motion lint NAME [--every 1]                       # exits 1 when it finds something
```

- **Registry:** `videos/mod.hd` lists the videos by name.
- **`sheet`:** a whole video as one image an AI can read in one look. It
  is a one-frame composition of clipped, scaled frames, drawn through the
  same pipeline.
- **`lint`:** runs on the display list, not on pixels. It reports text
  that starts outside the frame and frames that draw nothing, joined over
  the frames they last.

## Errors

- `@error` enums per stage: `ResolveError` (shaping), `RenderError`
  (canvas, encoder, files), wrapping the stage below with `@from`.
- Native calls return negative codes. Each trait has its own table of
  codes, which turn into variants with a message.
- A view can't fail: it's pure and total. Bad input, such as a negative
  size, is clamped in builders.

## Testing

| Layer | How it's tested |
|---|---|
| `time`, `motion`, `geom`, `text` | unit and property tests (springs settle, tween hits its ends, trim is monotonic) |
| `layout` | a fixed-width measurer: exact boxes for rows, columns, alignment |
| `resolve` | a fake `Shaper`: display list snapshots for small scenes |
| `render` | fake `Canvas` and `Encoder` that record calls: repeated frames skip `draw`, files written |
| native | integration tests run the real program: a still, a short video, an error exit |
| videos | a smoke test per composition: every 10th frame resolves without error |

## Performance

Not a goal for its own sake. The obvious paths are open: one native call
per frame, the GPU and encoder working in parallel, repeated frames
skipped, and shaping cached by (font, size, weight, text).

Measured on the intro (1320 frames at 1920x1080): about 4.1-4.4 s to
render. Resolving every frame in hd takes 0.5 s of that. ffmpeg's x264
alone takes 3.0 s on the same frames, so rendering is bound by the encoder.

## Plan

1. **Done.** Split `Gpu` into `Shaper`, `Canvas` and `Encoder`. Add
   `display` and `resolve`, one `draw` call per frame, and the fakes. Move
   today's demo onto them.
2. **Done.** `time`: clips, `series`, transitions. Move the demo to `series`.
3. **Done.** `layout`: `row`, `column`, `stack`, `canvas`, and paint
   transforms about the box's center.
4. **Done.** `style`: gradients, shadows. Native: gradient brushes, blurred
   rectangles, clips. Also colored text spans, `code` highlighting and
   `background`.
5. **Done.** CLI: registry, `list`, `sheet`, `lint`.
6. **Done.** Assets: images.
7. **Done.** Audio.
8. **Done.** Native pipelining and repeated frames.
9. **Done.** `videos.intro`: a 44-second introduction to hd, made with all
   of the above.
