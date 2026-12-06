---
name: nippo
description: Write, preview and render videos with nippo, a code-first video library in hd-lang where every frame is a pure function of time, drawn on the GPU and encoded with ffmpeg. Covers starting a project from nippo's template, the model (views with the `$ Drawing` effect, clips with their own clocks, `series`/`parallel`/`at` timelines), text and layout, motion (`progress`, springs, keyframe tracks, stagger), looks and WGSL shaders, the project's own fonts, images, footage, audio and SVG, charts, code, math and captions, the `check`/`still`/`sheet`/`render` loop for seeing frames before rendering, and the mistakes that don't check. Use when asked to make, edit or render a video, animation, title card, explainer, promo or motion graphic with nippo, or when a `.hd` file imports `dep.nippo`.
---

# Make Videos with nippo

A nippo video is hd code. A view draws one frame from the time it is
asked for; nothing carries over from frame to frame, so any frame renders
on its own and the same code always gives the same frame. nippo lays the
frames out, draws them on the GPU and hands them to ffmpeg.

Write hd with the **hd-lang skill** open: nippo code is hd, and hd is
neither Python nor Rust. This skill covers what nippo adds.

## Start

```sh
hd new -t HerringtonDarkholme/nippo-starter my-video   # hd 0.0.10 or later
cd my-video
hd fetch                                   # nippo, and its renderer for this machine
hd test                                    # the starter's tests
hd run --release -- list                   # the projects it has
hd run --release -- render hello --out hello.mp4
```

The renderer needs a GPU (Metal on macOS, Vulkan on Linux) and `ffmpeg`
on the `PATH`. Every command runs from the project folder: paths to
fonts and assets are relative to it.

A project is:

```text
hd.toml        grants the renderer's capabilities; depends on nippo
src/main.hd    command_line!([hello.project(), ...]): one entry per video
src/hello.hd   a video: fonts(), video(), project(), build!(), tests
fonts/         the font files the text names
assets/        images, sound, footage, SVG (your choice of folder)
```

Everything comes from one flat list: `use dep.nippo.{Video, text, ...}`.
A name that isn't in `dep.nippo` isn't public. `hd doc dep.nippo.NAME`
prints any item's signature and documentation.

## The Loop

Do this after every change. Don't render the whole video to find out
whether one frame is right.

1. `hd check`, then `hd test`. Fix the first error first.
2. `hd run --release -- check NAME`: runs the video's checks, compiles
   its shaders, and reports missing fonts, overlaps and bad assets with
   the time and the fix.
3. `hd run --release -- still NAME --at MS --out frame.png`, then **look
   at the PNG**. Check a frame at each moment that matters: before a
   motion starts, in the middle, after it settles, and both sides of
   each cut.
4. `hd run --release -- sheet NAME --every MS --out sheet.png`: a grid of
   frames across the whole video, with times. One image shows the pacing.
5. `hd run --release -- render NAME --out NAME.mp4` when the frames are
   right. Add `--codec prores` or `vp9` for video with alpha. `deliver`
   checks a finished file's frames, size, rate, length and sound.

`profile NAME` times frames by stage when a video renders slowly, and
`--draft` draws effects at half resolution for quick looks.

## The Model

```hd
pub fn video() -> Video:
    Video::new(Target::landscape_1080p(), Rate::new(30, 1), sec(4), hex("#0b1020"), fonts())
        .scene(fn(): card())

fn card() -> Child $ Drawing:
    shown := column(gap=36.0, align=.Center):
        text("Motion, written.", size=120.0, weight=800.0, font=FONT, color=Color::white())
            .reveal_words(ms(200), ms(160), ms(420))
        text("Videos as code", size=44.0, font=FONT, color=hex(MUTED))
            .opacity(progress(ms(1200), ms(1900), ease=.EaseOut))
    shown.center_in(1920.0, 1080.0)
```

- **A view is a function with `$ Drawing`.** It returns a `Child` (one
  drawn thing) and may draw children: every call like `text(...)` or
  `rect(...)` inside a trailing block (`column(...):`, `group:`,
  `canvas(w, h):`) adds a child. A scene is a closure that draws:
  `.scene(fn(): card())`.
- **Time is read, not stored.** `now()` is the current frame's time on
  the nearest clock; `progress(from, to, ease=...)` is 0 before `from`,
  1 after `to`, eased between. Every animated value is computed from
  these. Write no counters and no state.
- **Clips have their own clocks.** `Clip::from_view(duration, fn(): ...)`
  is a view that starts at 0. `series([a, b, c], overlap=ms(600),
  transition=wipe_transition())` plays clips one after another;
  `parallel([...])` layers them; `at(start, clip)` places one. A
  `Video` plays a clip with `.picture(clip)`, or one view with
  `.scene(...)`.
- **Clips retime.** `.speed(0.5)`, `.reverse()`, `.trim(from, length)`,
  `.freeze(at, length)`, `.loop_for(length)`, `.hold(extra)`, and
  `.echo(count, spacing, decay)`, `.trail(length)`, `.motion_blur()`
  sample the clip at other times. `clip.show()` draws it in a view.
- **Files are read once, before frames.** A project's `build!` (with
  `$ Preparing`) loads fonts, images, footage, audio and SVG; views only
  use what was prepared. See [examples/media.hd](examples/media.hd).
- **Units are pixels of the target**, from the top left, as `f64`:
  write `120.0`, not `120`. Times are `Time`: `ms(300)`, `sec(2)`.

## Examples

Each is a complete project file, checked, tested and rendered against
nippo by [`tests/skill/check.sh`](https://github.com/HerringtonDarkholme/nippo/tree/main/tests/skill) in nippo's repository. Start from the closest one.

| To | Start from |
| --- | --- |
| a title card: word reveals, a spring, a glow, fades | [examples/title.hd](examples/title.hd) |
| several scenes with transitions, stagger, keyframes, retiming and a WGSL look | [examples/scenes.hd](examples/scenes.hd) |
| your own images, footage, music, sound effects and SVG, with checks | [examples/media.hd](examples/media.hd) |

nippo's own examples cover the rest: charts, code walkthroughs, math,
narration and captions, particles, 3D-looking products, portrait social
cuts, alpha overlays. They are in
[`src/examples/`](https://github.com/HerringtonDarkholme/nippo/tree/examples/src/examples)
and import `pkg.prelude`; in a project, import the same names from
`dep.nippo`.

[api.md](api.md) lists nippo by job.

## Mistakes That Don't Check

| Symptom | Fix |
| --- | --- |
| `private-module` for `dep.nippo.something` | import from `dep.nippo` itself: `use dep.nippo.{Clip}` |
| text draws in a system face, not yours, with no error (`check` passes too) | `font=` must equal a `family` in `fonts()` exactly; look at a still to catch it |
| `there is no image called "assets/logo.png"` from `check`, `still` or `render` | list every prepared image the frames draw: `.images([logo, photo])` |
| `type-mismatch: expected f64, found an integer literal` | sizes and positions are `f64`: write `120.0` |
| `type-mismatch` on arithmetic with a loop index | convert it: `f64(i) * 180.0`, `ms(150) * i64(i)` |
| `doc-comment-without-target` | `##` documents a `fn`, `struct` or `enum`; above a `NAME := ...` constant write `#` |
| `binding-not-yet-visible` | module constants are bound in order: move the constant above its first use |
| a motion jumps instead of easing | its `progress` window is too short, or starts before the clip's clock does: each clip's time starts at 0 |
| a frame looks right alone but wrong in the film | check the frames on both sides of each cut: `series` overlaps clips by `overlap` |
| an image file is refused while preparing | images are PNG or JPEG; convert others with ffmpeg first |

## Style

- One view per idea, each named for what it draws. Keep colors, fonts and
  timings as module constants at the top.
- Pace with named times (`TITLE_IN := ms(600)`), not scattered literals.
- Give motion room: 400–800 ms for most moves, an ease on everything
  (`.EaseOut` for entrances, `.EaseInOut` for moves), and a hold after a
  motion settles so the viewer can read it.
- Text inside the safe area: `.verify([Check::text_inside_safe_area(),
  Check::no_missing_glyphs()])` makes `check` and `render` enforce it.
- Write `tests:` for what needs no GPU: durations, the values a track or
  spring reaches, the data behind a chart.
