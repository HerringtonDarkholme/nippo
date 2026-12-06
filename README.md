<p align="center">
  <img src="docs/images/nippo-banner.jpg" alt="nippo, its letters built from particles in blue to lime" width="100%">
</p>

<p align="center"><b>Motion, written.</b><br>Videos as code in <a href="https://github.com/HerringtonDarkholme/hd-lang">hd</a>, drawn on the GPU.<br><a href="https://herringtondarkholme.github.io/nippo/">herringtondarkholme.github.io/nippo</a></p>

---

nippo is a code-first motion graphics library. A video is an hd program, and every frame is a pure
function of time: `view(t)` describes what is on screen, and a native renderer (Vello and WebGPU)
draws it and encodes the result. hd decides; native executes.

- **Components are functions.** A title, a chart or a whole scene is an ordinary hd function of local
  time that draws into a block. Compose with clips, series, overlaps and transitions.
- **Looks are library code.** Glow, blur, glass, light rays, film finishes and transitions are hd
  functions over one primitive: a WGSL shader over other nodes. Write your own the same way.
- **Everything is sampleable.** Preparation (fonts, footage, meshes, a score) happens once; any frame
  can be rendered on its own, in any order, with the same result.
- **Batteries included.** Kinetic type and text morphs, particles, charts and counters, syntax-highlighted
  code with token morphs, Typst math, SVG, footage with retiming, lathed and extruded 3D, and a
  synthesizer for scores written in code.

## A taste

```hd
## A title, word by word, with a rule that draws on.
fn title() -> Child $ Drawing:
    rule := progress(ms(600), ms(1400), ease=.EaseOut)
    heading := column(gap=32.0, align=.Center):
        text("First light for nippo", size=96.0, weight=800.0, color=Color::white())
            .reveal_words(ms(100), ms(140), ms(360))
            .style_words(.Last, color=.Some(hex("#67e8f9")))
        rect(0.0, 0.0, 720.0 * rule, 6.0, hex("#67e8f9"), radius=3.0)
    heading.center_in(1920.0, 1080.0)

pub fn video() -> Video:
    Video::new(Target::landscape_1080p(), Rate::new(30, 1), sec(3), hex("#0b1020"), FontSet::bundled())
        .picture(Clip::from_view(sec(3), fn(): title()))
```

The full example is [`src/examples/first_light.hd`](src/examples/first_light.hd). Every project in
[`src/examples/`](src/examples/) is a working reference for the API.

## Get started

You need [hd](https://github.com/HerringtonDarkholme/hd-lang) 0.0.10 or later, `git` and `ffmpeg`,
and a GPU that wgpu supports (Metal, Vulkan or DX12). Releases carry the native renderer prebuilt
for macOS (Apple silicon and Intel) and Linux (x86_64 and arm64), and hd downloads the one for your
machine.

```sh
curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh | sh   # hd
brew install ffmpeg

hd new -t HerringtonDarkholme/nippo-starter my-video
cd my-video
hd fetch                                          # nippo, and its renderer for this machine
hd run --release -- render hello --out hello.mp4
```

[nippo-starter](https://github.com/HerringtonDarkholme/nippo-starter) is one 5-second video: a
title over a ribbon of light and a frame counter, in its own font, with tests. `hd fetch` checks the
renderer against the release's `SHA256SUMS` and pins its hash in `hd.sum`. Edit `src/hello.hd`,
then `hd test` and render again.

With hd 0.0.9, or on another platform, nippo's installer makes the same project and downloads or
builds the renderer itself (building needs [Rust](https://rustup.rs)):
`curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/nippo/main/install.sh | sh -s my-video`.

[Getting started](https://herringtondarkholme.github.io/nippo/docs/getting-started.html) covers the same steps by hand, what each file of the
starter does, the commands, and the errors you might meet. For the API, read the
[examples](src/examples/) and the [authoring chapter](https://herringtondarkholme.github.io/nippo/docs/design/1-authoring.html).

## Working on nippo

To run the example projects in this repository you also need a Rust toolchain, to build the
renderer.

```sh
# Build the native renderer once (and after changes under native/). TRIPLE is this
# machine's target (rustc -vV | grep host); the file is .so on Linux, .dll on Windows.
hd build    # writes native/include/nippo.h, which the renderer compiles against
(cd native/provider && cargo build --release)
mkdir -p native/TRIPLE
cp native/provider/target/release/libhd_motion.dylib native/TRIPLE/

hd run --release -- list                                          # the projects
hd run --release -- still showcase --at 12000 --out frame.png      # one frame, at 12 s
hd run --release -- render showcase --out showcase.mp4             # the whole video
hd run --release -- deliver showcase --crf 16 --preset slow --out showcase.mp4   # with delivery checks
hd run --release -- job showcase --workers 4 --out showcase.mp4    # in parallel processes
hd run --release -- profile showcase --every 2000                  # where the time goes
```

Projects worth starting with:

| Project | What it shows |
|---|---|
| `showcase` | every feature in 58 s, cut to a score written in code |
| `construct` | *Particle Construct*, the new film built to a full design spec (in progress) |
| `first-light` | the smallest video through the whole path |
| `effects`, `transitions`, `surfaces` | looks, transitions and glass |
| `footage`, `formula`, `data-story` | video files, Typst math, charts |
| `bench-showcase` | the showcase's 42 s first cut, which [`bench/remotion`](bench/remotion) rebuilds in Remotion |

## With an AI agent

[`skills/nippo`](https://herringtondarkholme.github.io/nippo/skills/nippo/SKILL.html) is an agent skill for writing nippo videos. It teaches an
agent the model, the loop of checking a few frames before rendering, the API by job, and the mistakes
the compiler doesn't catch, with three complete examples that are checked against nippo. Use it with
the [hd-lang skill](https://github.com/HerringtonDarkholme/hd-skill), since nippo code is hd. Install both:

```sh
npx skills add HerringtonDarkholme/hd-skill
npx skills add HerringtonDarkholme/nippo
```

Or copy `skills/nippo` into your agent's skills folder (`.claude/skills/` for Claude Code).

## Speed

Speed comes first: an effect that costs too much gets a cheaper level or is cut. nippo renders in one
process at roughly 160–200 frames per second for the 1080p showcase cut on an M3 Max, waiting mostly on x264. `bench/race.py`
times nippo against the same film in Remotion with matching encoder settings. A clean, quiet-machine
result is pending ([#17](https://github.com/HerringtonDarkholme/nippo/issues/17)), and the open speed
work is tracked in issues [#13](https://github.com/HerringtonDarkholme/nippo/issues/13)–[#16](https://github.com/HerringtonDarkholme/nippo/issues/16).

## Documentation

- [Design](https://herringtondarkholme.github.io/nippo/docs/design/index.html): goals, principles, and chapters on authoring, time, content,
  rendering, the native boundary, verification and status.
- [Background](https://herringtondarkholme.github.io/nippo/docs/background.html): research, measurements and the reasoning behind decisions.
- [Particle Construct](https://herringtondarkholme.github.io/nippo/docs/design/showcase/particle-construct.html): the design spec for the new film.
