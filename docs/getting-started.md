# Getting started

From nothing to a rendered video. You need a Mac with Apple silicon; nippo's renderer is built for
`aarch64-apple-darwin` only.

## 1. Prerequisites

| Tool | Why | Install |
|---|---|---|
| [hd](https://github.com/HerringtonDarkholme/hd-lang) | compiles and runs the project | `curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/hd-lang/main/install.sh \| sh`, then add the folder it prints to your `PATH` |
| `ffmpeg` and `ffprobe` | encode the movie; read footage | `brew install ffmpeg` |
| `git` | `hd` fetches dependencies with it | `xcode-select --install` |

You don't need Rust. Each nippo release carries its native renderer prebuilt, in
`native/aarch64-apple-darwin/libhd_motion.dylib`. (To build hd itself from source instead:
`cargo install --locked --git https://github.com/HerringtonDarkholme/hd-lang hd-lang`.)

## 2. Create a project

```sh
curl -fsSL https://raw.githubusercontent.com/HerringtonDarkholme/nippo/main/install.sh | sh -s my-video
```

The script stops early if something is missing. Then it copies the starter of the newest release
into `my-video`, runs `hd add HerringtonDarkholme/nippo@VERSION` there and runs the tests once.
`NIPPO_VERSION=v0.1.0` picks a release.

By hand, it is the same few steps:

```sh
git clone --depth 1 --branch v0.1.0 https://github.com/HerringtonDarkholme/nippo /tmp/nippo
cp -R /tmp/nippo/templates/starter my-video
cd my-video
hd remove nippo                       # the template points at the nippo around it
hd add HerringtonDarkholme/nippo      # the newest release; writes hd.toml and hd.sum
hd test
```

## 3. Render

```sh
hd run --release -- render hello --out hello.mp4
```

The first run compiles nippo, which takes a few seconds; later runs reuse it. The output is a
5-second, 1080p, 30 fps H.264 file. Other commands:

```sh
hd run --release -- list                                   # the projects in this package
hd run --release -- check hello                            # layout and shader checks; silent when all pass
hd run --release -- still hello --at 2500 --out frame.png  # one frame, at 2.5 s
hd run --release -- sheet hello --out sheet.png            # a contact sheet, a frame a second
hd run --release -- deliver hello --out hello.mp4          # render, then check the file
hd run --release -- render hello --codec prores            # also hevc, h264-hw, hevc-hw, vp9
```

## 4. What is in the starter

```text
my-video/
  hd.toml          the package: its grants and its nippo dependency
  hd.sum           the dependency's recorded hash; commit it
  src/main.hd      the command line: nippo's commands over this package's projects
  src/hello.hd     the video, its project and its tests
  fonts/           Figtree, the font the video's text names, and its license
```

- **`src/hello.hd`** is the video. `video()` is a `Video` whose scene draws three things: a ribbon,
  the title and a counter. Each reads the time of the frame it draws, with `progress(...)` or
  `now()`. A frame is a pure function of time, so any frame renders on its own. `project()` names
  the video for the command line and lists its fonts.
- **`src/main.hd`** hands the projects to `command_line!`. To add a second video, write
  `src/intro.hd` with its own `project()` and list it: `command_line!([hello.project(), intro.project()])`.
- **Fonts are files of your package.** `FontSet::of([FontFace { family: "Figtree", path:
  "fonts/Figtree.ttf" }])` loads the file before anything is laid out. Text names the family:
  `text(..., font="Figtree")`. The path is relative to the folder you run `hd` in. Add
  `hash: "<sha-256>"` to pin a file, so a changed font fails to load.
- **`hd.toml`** grants what the program may reach. The four `dep.nippo.native` traits are the
  renderer (fonts, GPU, footage, encoder) and `hd` loads them only when granted. `Http` is off;
  turn it on only for narration through ElevenLabs.
- **`tests:`** at the end of `hello.hd` run with `hd test`. They check what needs no GPU: the
  counter's arithmetic and the video's length.

Everything a project names comes from `dep.nippo`, one flat list: `use dep.nippo.{Video, text, ...}`.
[`src/lib.hd`](../src/lib.hd) lists it. The [examples](../src/examples/) show the rest of the API:
clips and transitions, looks, particles, charts, code, math, footage and sound.

## 5. When something goes wrong

| You see | It means | Do |
|---|---|---|
| `native-provider-missing: package nippo has no C provider hd_motion for target aarch64-apple-darwin` | the nippo you depend on has no prebuilt renderer: a commit that isn't a release, or a checkout you haven't built | depend on a release (`hd add HerringtonDarkholme/nippo`), or build the checkout as below |
| `missing-capability: main requires dep.nippo.native.Gpu ...` | `hd.toml` lacks a grant | copy the `[capabilities]` table from the starter |
| `the C provider hd_motion ... was built for another version` | the renderer and the hd code disagree, usually a checkout rebuilt halfway | rebuild the renderer, or use a release |
| `preparing hello: ... fonts/...` | a font path doesn't exist from where you ran `hd` | run from the project folder, or fix the path in `fonts()` |
| `ffmpeg` not found while rendering | the encoder isn't on `PATH` | `brew install ffmpeg` |
| text drawn in the wrong font | text names a family the project didn't load | load the font in `fonts()` and name it with `font=` |

`FontSet::bundled()` (Inter and JetBrains Mono) and `number(...)`, which always uses Inter, read
`fonts/` from the current folder. They work inside the nippo repository; in your own package, give
your fonts by path as the starter does.

## Working from a nippo checkout

To use an unreleased nippo, or to change nippo itself, depend on a checkout. You need a Rust
toolchain (`curl https://sh.rustup.rs -sSf | sh`) to build the renderer:

```sh
git clone https://github.com/HerringtonDarkholme/nippo
cd nippo
(cd native/provider && cargo build --release)
mkdir -p native/aarch64-apple-darwin
cp native/provider/target/release/libhd_motion.dylib native/aarch64-apple-darwin/
cd ..
sh nippo/install.sh my-video    # the starter, depending on ./nippo by path
```

Rebuild the renderer after pulling changes under `native/`.
