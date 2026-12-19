# X_eTaL-shaders -- Implementation Plan

Programmable shading in X_eTaL (the eXperimental Extensible Typed
Array Language): ordinary X_eTaL functions for the mathematics, a
macro library for the declarations (stages, uniforms, resources), and
a compiler that turns them into validated WGSL, and through Naga into
Metal, Vulkan, Direct3D and OpenGL shaders. The same function runs in
the X_eTaL evaluator, which is the specification.

| Repo | Answers |
| ---- | ------- |
| X_eTaL | what the language is |
| X_eTaL-libraries | general mathematics written in it (vectors, matrices, ray tracing, glass) |
| X_eTaL-gpu | how a whole-array program runs on a GPU: scheduled kernels, OpenCL and Mojo |
| X_eTaL-graphics | how a scene is drawn: wgpu, pipelines, passes, windows, today with hand-written WGSL |
| X_eTaL-extensions | how X_eTaL programs call native code |
| **X_eTaL-shaders** | **how one pixel, vertex or instance is computed: X_eTaL compiled to a shader another renderer loads** |

Sources: `docs/research.pdf` (text in `docs/research.txt`), a design
conversation, archival and NOT normative. Its second half revises its
first (no second IR for arithmetic, no second renderer), and says it
built nothing; what this plan takes from it was checked against the
siblings on 2026-12-15 ("What was measured" below). The decisions here
govern where the two disagree.

This work was open: X_eTaL-graphics lists "X_eTaL to WGSL shader
generation" in its research track with no saga, and X_eTaL-extensions'
plan calls per-pixel shading "a graphics-stage contract X_eTaL-gpu does
not have" (its ask E12 leaves it out by name).

## What was measured (2026-12-15)

X_eTaL-gpu's `lower_function(text, params, dir, uses)` lowers one
X_eTaL function for arguments of given types and shapes to its IR
(XIR). That is the operation a shader compiler needs: the shapes come
from the shader's interface, not from the program. Probed at
X_eTaL-gpu 9766314, in a scratch clone:

| Function | Result |
| -------- | ------ |
| Lambert diffuse (`c * a + (1.0 - a) * 0.0 m_ax '+ r_/ n * l`) | lowers: 13 values, 4 of them the inputs |
| normalize, `f_loor` checkerboard, clamp, swizzle (`3 2 1 s_elect c`), `4 by 4 '+ '* i_nner` with a vector, `^`, `s_in` | lower |
| a uv gradient built with `c_at` | lowers |
| the GGX BRDF of X_eTaL-graphics' `lib/shade.wgsl`, rewritten in X_eTaL | lowers with `regions` on: 81 values and one branch |
| a 32-step ray march with `p_ower` | 228 values unrolled; with `regions` on, 5, one of them a loop region |
| a three-argument function in a library file, called from a wrapper | lowers (named functions work) |
| a function giving a tuple | refused; but `(a, b) := f x` then `a` lowers, so one lowering per component works |
| a run-time `c ? a` guard | refused plain; a `select` with `regions` on |
| X_eTaL-libraries' Vector3 `v:d_ot` | lowers with three run-time guards (finite checks) around one multiply and one reduce |
| `a_tan`, `t_anh`, `e_rf`, `c_eiling` | refused: not in XIR |
| `x * 1e300` | lowers without complaint: no f32 holds it, so the check must be ours |
| a refusal | names the X_eTaL construct but not its line |

| Pin | Result |
| --- | ------ |
| the lowering on X_eTaL bcdd353 (X_eTaL-gpu's pin) | builds |
| on X_eTaL c8b09e7a (the pin X_eTaL-graphics and X_eTaL-extensions share) | builds, the probes give the same |
| on X_eTaL d02110b8 (2026-12-14) | fails: one call, `hooks` in `lower/src/constant.rs`, has a new argument |
| a workspace here with the lowering as a path dependency in `work/`, beside naga 30.0.2 | builds, native and for wasm32 (built only, not run in a browser) |

So the compiler's front half exists. What is missing, and is this
repository: the profile (what a shader may contain and what numbers
mean), the WGSL emitter, stages and interfaces, the macros, the
artifacts, the tests against a GPU, and the studio.

## Decisions

**S1. A profile of X_eTaL, not a language.** A shader is an X_eTaL
function inside a checked subset. No new grammar, type, annotation or
built-in is asked of X_eTaL, and no second parser or type checker is
written here. `docs/shader-profile.md` (Saga 1 step 2) is the
subset's definition and has a test for every line of it.

**S2. Functions for mathematics, macros for declarations.** A lighting
function does not know which stage or API runs it, and can be called
and tested in the evaluator. Macros (`Shader.xtlm`, imported as `sh:`)
say what the GPU needs to know. A plain named function can be compiled
without any macro, by naming it and its interface on the command line.
A macro expands to ordinary X_eTaL the evaluator also runs; none
produces WGSL text.

**S3. Shapes come from the interface.** X_eTaL's array types do not
carry a rank and will not (its decision T7; X_eTaL-gpu's ask G3 was
declined). An interface gives each parameter a scalar type and a
shape, and the function is specialized to them.

| Interface shape | Float in WGSL |
| --------------- | ------------- |
| one value | `f32` |
| 2, 3 or 4 | `vec2<f32>`, `vec3<f32>`, `vec4<f32>` |
| 4 by 4 (and 2 by 2, 3 by 3) | `mat4x4<f32>` (S6 gives the order) |
| any other fixed shape | `array<f32, N>`, row order |

**S4. X_eTaL-gpu's lowering and XIR are reused, not copied.** They are
path dependencies at `GPU_COMMIT` (`components/lower`,
`components/xir`). XIR stays the IR of the arithmetic. This repository
adds only what XIR does not model: a shader module (entry points,
stage inputs and outputs, uniforms, resources) whose bodies are XIR
programs. A reduction inside a shader is inline code, never a
dispatch. If the accelerator IR moves (X_eTaL-overview's decision
D-ACCEL), one crate here changes.

**S5. WGSL first, Naga for the rest.** The emitter writes readable
WGSL. Naga (the version X_eTaL-graphics uses) validates every output
and translates it to MSL, SPIR-V, HLSL and GLSL. No other emitter is
written here.

**S6. Numbers are a written policy, and nothing narrows silently.**
X_eTaL computes in f64 and i64, a portable shader in f32 and i32. The
policy, settled in the profile with a test each:

- Float becomes f32. A literal no f32 holds is refused; one that rounds
  is allowed.
- Int becomes i32. A literal outside i32 is refused.
- Positions count from 1 in X_eTaL and from 0 in WGSL: a written
  position is checked and shifted at compile time.
- A matrix is rows first in X_eTaL and columns first in WGSL. The
  emitter accounts for it, and the interface file says how the host
  lays out the bytes.
- `d_iv` and `m_od` are floored; WGSL's truncate.
- `r_/` folds from the right; WGSL's `dot` promises no order. Results
  agree within a stated tolerance, not bit for bit.
- NaN, infinity, division by zero, `^` with a negative base: each is
  said to be defined, refused, or the author's to avoid.

**S7. A guard is never dropped.** A library guard whose condition is
known at compile time folds. One that depends on run-time values
refuses the compilation and names its message. A shader cannot stop
with an error, so discarding the check is the one thing not done.
Proposed, for the user to confirm in Saga 2: an opt-in in which a
failed guard makes the pixel magenta, so it is visible.

**S8. No silent CPU fallback.** X_eTaL-gpu can have the evaluator
compute what a device cannot (`lower_file_full`). The compiler here
never uses that path: what the profile lacks is a compile error.

**S9. Artifacts are the boundary.** `xetal-shader compile` writes
`NAME.wgsl`, `NAME.interface.json` (entry points, inputs, outputs,
bindings, byte layouts, needed features) and `NAME.map.json` (WGSL
lines to X_eTaL lines). The `.xtl` is the source; the same input and
pins give the same bytes. A renderer loads the artifacts and needs no
Cargo dependency on this repository, so X_eTaL-graphics and this one
never depend on each other in a circle.

**S10. Interfaces are versioned contracts.** Each is a file in
`interfaces/`, in X_eTaL's data notation (`.xtln`; X_eTaL's
`xetal-xtln` crate reads it). Proposed with X_eTaL-graphics, which
owns the pipelines they describe:

| Interface | For | Saga |
| --------- | --- | ---- |
| `flat-v1` | unlit triangles with vertex colors | 1 |
| `surface-v1` | the color of a lit surface: base color (already sampled), normal, light, view, material | 4 |
| `instanced-v1` | an instance's transform and color from its number and time | 4 |
| `post-v1` | a full-screen pass over a finished picture | 4 |
| `compute-v1` | a compute kernel over storage buffers | 7 |

**S11. Boundaries.** A need elsewhere is an ask, never an edit:

| Topic | Here | There |
| ----- | ---- | ----- |
| drawing | one small offscreen harness, for tests only | X_eTaL-graphics: windows, scenes, passes, resources. No new host and no second renderer |
| whole-array GPU programs | only a shader's own compute stage (Saga 7) | X_eTaL-gpu: scheduling, and a WGSL compute backend if it takes one (E12) |
| general mathematics | shader-sized functions with no run-time guards (`libs/Shader`) | X_eTaL-libraries: vectors, matrices, noise, optics, once a second user exists |
| hand-written WGSL | never replaced from here; it is the reference to compare with | X_eTaL-graphics `shaders/wgsl/` |
| the arithmetic IR | a user of it | X_eTaL-gpu today; D-ACCEL decides later |

**S12. Pins.** `XETAL_COMMIT` (c8b09e7a to start: the one commit that
X_eTaL-graphics and X_eTaL-extensions share and the lowering builds
on), `GPU_COMMIT` (9766314), `GRAPHICS_COMMIT` (e6f6702, for its
shaders as references) and `LIBRARIES_COMMIT` (71a1b81). The
lowering's manifest expects X_eTaL at `work/xetal` inside its own
repository, so the toolchain script makes one X_eTaL clone and links
it there; an X_eTaL crate used here directly must be named by that same
path, or Cargo takes it for a second package. A pin moves at a saga's start or when an ask lands, in its
own commit, after the gate.

**S13. Three witnesses.** For every compiled function: the evaluator
(f64, the specification), the XIR interpreter in f32 (what single
precision alone does), and the shader on a GPU, read back. Ints and
Bools agree exactly, Floats within a tolerance the test states. A
difference between the first two is precision; between the last two,
a compiler bug.

**S14. Headless, and honest about hardware.** Everything but the GPU
witness runs with no GPU. A GPU test that finds no adapter skips with
a message; on Linux, Mesa's llvmpipe is an adapter. No result is
claimed for a backend it did not run on.

**S15. Rust, bash, X_eTaL.** One Cargo workspace (`work/` excluded),
small crates within sw-checklist's limits. Scripts are bash 3.2
compatible; `just` is the entry point. No Python in the gate. The
studio is Rust, Yew and WASM.

## The DSL

Settled in Saga 2 step 1 with the user; this is the starting point. An
illustration, not yet working code:

```
"sh:" u_se< "Shader"

## Diffuse light: n and l unit vectors, c the surface's color.
u:l_ambert := { n l c -> c * 0.15 + 0.85 * 0.0 m_ax n sh:d_ot l }
```

Macros, the research's list in the order they are wanted:

| Macro | Declares | Saga |
| ----- | -------- | ---- |
| `sh:f_ragment<`, `sh:v_ertex<` | a function as an entry point for a named interface | 2 |
| `sh:u_niform<` | a parameter the host sets, with its default and range (the studio's sliders) | 2 |
| `sh:s_hader<` | a unit: the stages that go together | 2 |
| `sh:t_exture<`, `sh:s_ampler<` | a texture and how it is read | 6 |
| `sh:c_ompute<`, `sh:s_torage<`, `sh:w_orkgroup<` | a compute stage and its buffers | 7 |

`l_ocation<`, `b_uiltin<` and `p_ipeline<` from the research are not
planned: the versioned interface (S10) already says them. One is added
only when a shader needs an interface nobody has written.

Functions (`Shader.xtl`), each with an X_eTaL definition the evaluator
runs, most recognized by the compiler as a WGSL built-in: `d_ot`,
`c_ross`, `l_ength`, `n_ormalize`, `r_eflect`, `r_efract`, `m_ix`,
`c_lamp`, `s_tep`, `s_moothstep`. `s_ample`, `d_fdx` and `d_fdy` (Saga
6) depend on a pixel's neighbors, so their evaluator versions work on
a whole picture.

## The tools

```
xetal-shader check FILE              # is it in the profile? reasons, with lines
xetal-shader compile FILE --target wgsl|msl|spirv|hlsl|glsl
xetal-shader inspect FILE --ir       # the XIR and the shader module
xetal-shader reflect FILE            # the interface, as JSON
xetal-shader render FILE --cpu|--gpu # a picture, by the evaluator or a GPU
xetal-shader test FILE               # the three witnesses compared
xetal-shader bench FILE
```

`check`, `compile` and `inspect` come in Saga 1; `reflect`, `render`,
`test` and `bench` in Saga 3.

## Layout

```
crates/        shader-lower shader-profile wgsl-text shader-wgsl shader-live shader-module shader-interface shader-cli
               shader-gpu (the test harness), later shader-studio
               (planned names, settled per step; split as sw-checklist asks)
libs/Shader/   src/ (Shader.xtlm, Shader.xtl) tests/ demos/ docs/
interfaces/    flat-v1.xtln ...
examples/      live/ (the live page's shaders), triangle/ (flat-v1); one directory a shader: the .xtl, its artifacts, its picture
tests/         profile/ compile-fail/ equivalence/ golden/
sagas/         the sagas not yet started: plan.md and steps/ each
scripts/       bash: toolchain, pins, gate, start-saga
docs/          plan.md shader-profile.md *-asks.md research.pdf research.txt
work/          pinned clones, built tools (never committed)
```

## Sagas

agentrail holds one active saga. Saga 1 is active; Sagas 2 to 5, which
make the DSL and its tools, are written out in `sagas/` and started
with `scripts/start-saga.sh NAME` once the one before is archived.
Their steps are confirmed or changed at that point from what the last
saga found. Sagas 6 to 9 are outlines.

### Saga 1 -- proof  [ACTIVE]

One X_eTaL function compiled to WGSL, drawn, and shown to be right.

| # | Step | Delivers |
| - | ---- | -------- |
| 1 | scaffold | pins and toolchain (S12), the Cargo workspace, scripts, gate, justfile; the lowering called from a crate here |
| 2 | profile | `docs/shader-profile.md`: the subset and the number policy (S6), each line with a test; our checks over the lowered program |
| 3 | wgsl | the emitter: an XIR program to one readable WGSL function, validated by Naga |
| 4 | cli | `xetal-shader check`, `compile`, `inspect`; the compile-fail tests |
| 5 | interface | `flat-v1`, the shader module, entry points, the three artifacts (S9) |
| 6 | triangle | the offscreen harness; X_eTaL-graphics' triangle with its color computed by X_eTaL, against its hand-written shader; a gradient |
| 7 | proof-retro | the report, the asks, Saga 2's steps confirmed |

Done when the triangle shaded by a compiled X_eTaL function matches
the one shaded by `triangle.wgsl`, and `just gate` proves it.

### Saga 2 -- dsl  [QUEUED: sagas/dsl/]

The macro library, and the parts of the language shaders need next.

| # | Step | Delivers |
| - | ---- | -------- |
| 1 | macro-design | `docs/dsl.md`: what each macro takes and expands to, how the compiler finds declarations; confirmed with the user before any is written |
| 2 | functions | `libs/Shader/src/Shader.xtl`: the function table above, in X_eTaL, tested in the evaluator |
| 3 | entry-points | `sh:f_ragment<`, `sh:v_ertex<`, `sh:s_hader<` |
| 4 | uniforms | `sh:u_niform<`, its WGSL layout, the host's byte layout in the interface |
| 5 | outputs | tuple results: a vertex stage's position and varyings |
| 6 | control | run-time branches and counted loops: `select`, `if`, `for` |
| 7 | diagnostics | an error names the X_eTaL file and line; guards (S7) |
| 8 | dsl-retro | the report, Saga 3's steps confirmed |

### Saga 3 -- witness  [QUEUED: sagas/witness/]

Confidence that does not come from looking at pictures, and the rest
of the command line.

| # | Step | Delivers |
| - | ---- | -------- |
| 1 | cpu-render | `render --cpu`: the evaluator applied to every pixel |
| 2 | gpu-readback | a compute wrapper around any function, its results read back; `test` compares the three witnesses |
| 3 | properties | seeded random inputs and random small programs; a failure shrinks to a small case |
| 4 | idioms | `'+ r_/ a * b` as `dot`, and its kin, each proved by the witnesses |
| 5 | targets | MSL, SPIR-V, HLSL, GLSL through Naga; which were compiled or run, and where |
| 6 | reflect-cache | `reflect`, and the cache: its key is the source, interface, target and compiler version |
| 7 | bench | `bench`: compile time, shader size, GPU time against hand-written WGSL |
| 8 | witness-retro | the report, Saga 4's steps confirmed |

### Saga 4 -- surface  [QUEUED: sagas/surface/]

Compiled shaders inside X_eTaL-graphics' renderer. Steps 1 to 4 need
nothing from it; step 5 waits for asks GR1 and GR2.

| # | Step | Delivers |
| - | ---- | -------- |
| 1 | surface-v1 | the interface, written against `lit.wgsl` and `lib/shade.wgsl` |
| 2 | brdf | the GGX BRDF in X_eTaL, against the `brdf` function of `shade.wgsl` on random inputs and on a lit sphere |
| 3 | post-crt | `post-v1` and a CRT display: curvature, scanlines, mask |
| 4 | instanced | `instanced-v1`: motion computed in the vertex stage from an instance's number and time, instead of arrays sent each frame |
| 5 | in-graphics | the triangle, the BRDF and the CRT loaded by X_eTaL-graphics from artifacts, its goldens the judge |
| 6 | surface-retro | the report, with the cost of each way to move 100,000 cubes |

### Saga 5 -- studio  [QUEUED: sagas/studio/]

The live page: X_eTaL on the left, the shader it becomes, the picture.

| # | Step | Delivers |
| - | ---- | -------- |
| 1 | gallery | a Yew page drawing precompiled examples through WebGPU, with sliders from the uniforms |
| 2 | views | the decorated source, the expansion, the IR, the WGSL and the other targets, linked line to line |
| 3 | compiler-wasm | the compiler running in the browser, off the page's main thread |
| 4 | editor | edit, recompile, errors in place; the last good shader stays up |
| 5 | compare | the evaluator's picture beside the GPU's, and their difference |
| 6 | publish | the site built locally, checked in a browser, published |
| 7 | studio-retro | the report, Sagas 6 to 9 reordered with the user |

### Saga 6 -- library (outline)

Textures and samplers, screen-space derivatives (both need ask GP4);
colors, procedural noise, signed distance fields and ray marching,
materials. Mathematics with a second user goes to X_eTaL-libraries.
One material, many shaders: variants generated by an X_eTaL program.

### Saga 7 -- compute (outline)

`compute-v1`, and with X_eTaL-gpu a WGSL compute backend (E12): arrays
that stay on the device and are drawn without a copy back. Needs one
wgpu device shared by compute and drawing, an agreement between three
repositories; designed with them first.

### Saga 8 -- applications (outline)

The users: console-3D and sw-campus (CRT glass, phosphor, painted
metal), evolving-game (water, weather, terrain), X_eTaL-games.

### Saga 9 -- research (outline)

Algebraic simplification, variants searched on CPU servers, inverse
rendering, differentiable and evolved shaders. Each needs its own
question and measure before it is a saga.

**The live demo came early** (2026-12-16, at the user's request, step 4
of Saga 1): `examples/live` drawn by `web/index.html`, precompiled, with
entry points written by hand in `crates/shader-live`. Saga 5 replaces
its page, and step interface its entry points.

## Traps already seen

- **The lowering does not check types, and inlines without end.** It took
  an Int for a Float (GP9), chose item by item where a guard's condition
  was an array (GP11), and overflowed its stack, ending the process, on a
  function that calls itself (GP10). `shader-lower` therefore checks types
  with `xetal-types`, and looks for cycles and size in Core, first; the
  profile refuses the conditions.
- **A test with nothing to expect passes.** The array condition was
  listed as refused and was accepted: its file had no `says:` line. The
  suite now fails on such a file.
- **The lowering's pin is behind X_eTaL.** It fails on X_eTaL of
  2026-12-14. Do not move `XETAL_COMMIT` past what it builds on (ask
  GP1).
- **Right to left.** `x * x > 0.5` is `x * (x > 0.5)`. Formulas carried
  over from WGSL need care: a parenthesis that WGSL needs is often not
  needed, and one it does not need often is. Compare numbers, not looks.
- **Library functions carry guards.** Vector3's `d_ot` is right on the
  CPU and refused in a shader (S7). `libs/Shader` is not a copy of it
  by accident.
- **Unrolled loops grow fast.** 32 ray-march steps are 228 values
  unrolled and one region with `regions` on. Loops go through regions.
- **`regions` starts a thread.** It compiles for wasm32, but a browser
  cannot start that thread: Saga 5 step 3 needs ask GP5 or its own way.
- **Branch bodies are text inside XIR.** Predicated operations and
  region bodies are nested programs; the emitter must walk them, not
  only the top level.
- **The caller's directory decides what a program finds.** The lowering
  reads its text as if it lay in the current directory, so a file's own
  neighbors are found only when the file is imported by its full path,
  ending in `.xtl` (`shader-lower` does). That gives its `l:` exports,
  not the `u:` functions of a program, and not a `.xtlm` beside it (ask
  GP8; it matters from Saga 2 step 3).
- **A value nobody uses leaves no text.** The emitter writes only what
  the result needs, so it looks for leftover checks and 64-bit numbers
  before it starts; a test holds a check nothing uses.
- **Valid WGSL may still be wrong.** Naga checks types, not meaning. On
  2026-12-16 each function of `tests/golden/`, and other shapes of them
  (116 runs), was run on an Apple M1 Max (Metal) from a throwaway
  program and agreed with the XIR interpreter in f32, the worst by
  2.5e-7. That program is not in the repository; step 6's harness is
  where such a test belongs.
