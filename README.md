<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-shaders/">Try it live in your browser</a></b>
  -- shaders written in X_eTaL, the WGSL they become, and the moving
  pictures they draw through WebGPU (current Chrome or Edge, Safari 26
  or later)
</p>

<p align="center">
  <a href="https://softwarewrighter.github.io/X_eTaL-shaders/"><img src="images/live-demo.png" alt="The live demo in Chrome: a ball with an orange and blue checkered pattern, lit from the upper right; buttons for the ball, waves, horizon, rings and light shaders above it; below it the X_eTaL function and the WGSL the compiler wrote from it" width="640"></a>
  <br>
  The ball shader on <a href="https://softwarewrighter.github.io/X_eTaL-shaders/">the live page</a>, in Chrome
</p>

# X_eTaL-shaders

Shaders written in [X_eTaL](https://github.com/softwarewrighter/X_eTaL),
the eXperimental Extensible Typed Array Language: ordinary array
functions compiled to WGSL, and from it to Metal, Vulkan, Direct3D and
OpenGL shaders, with a small macro library to say which function runs
where.

## Introduction

A shader is a small program a GPU runs once for every pixel, vertex or
instance, millions of times a frame. Most of what it does is
arithmetic on short arrays: a position, a direction, a color. That is
what an array language is for. In X_eTaL, the light falling on a
surface with normal `n` and color `c`, from direction `l`, is

```
c * 0.0 m_ax '+ r_/ n * l
```

with no vector types to declare and no special multiplication: a color
times a number is an array times a number.

This repository compiles such functions to shaders. The language
does not change. A shader is X_eTaL inside a checked subset, so the
same function also runs in the X_eTaL evaluator, where it can be
tested without a GPU, and whose answer the GPU must reproduce. Macros
say the rest: which function is a pixel's color, which values the
program drawing the picture may change.

## Summary

| Part | What |
| ---- | ---- |
| profile | the subset of X_eTaL a GPU can run, and what numbers mean there |
| compiler | `xetal-shader`: check a file, compile it, show what it became |
| `libs/Shader` | the macros (`sh:f_ragment<`, `sh:u_niform<`, ...) and functions (`sh:d_ot`, `sh:n_ormalize`, ...) |
| interfaces | versioned agreements between a shader and the renderer that loads it |
| tests | the evaluator, an interpreter in single precision and a GPU, compared |
| studio | a live page: X_eTaL, the shader it becomes, the picture |

How this fits with the repositories it builds on:

| Repository | What |
| ---------- | ---- |
| [X_eTaL](https://github.com/softwarewrighter/X_eTaL) | the language |
| [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries) | general mathematics |
| [X_eTaL-gpu](https://github.com/softwarewrighter/X_eTaL-gpu) | whole-array programs on GPUs; its translation of X_eTaL to an intermediate form is reused here |
| [X_eTaL-graphics](https://github.com/softwarewrighter/X_eTaL-graphics) | the renderer, which is to load the shaders compiled here |
| **X_eTaL-shaders** (this repository) | programmable shading in X_eTaL |

## Status

**Early.** Functions without loops become WGSL: the live demo draws five
of them (`examples/live/`), and `tests/golden/` holds more. The
`xetal-shader` command does the same for your own ([the tour](#tour)).
The page's shaders are compiled when it is built, not in the browser.
What a shader may contain is defined in [`docs/shader-profile.md`](docs/shader-profile.md); the plan is
[`docs/plan.md`](docs/plan.md). Trials behind it showed that
X_eTaL-gpu's translator already accepts the functions a shader needs
(diffuse light, a physically based material, a ray march), and what it
does not.

| Part | What | State |
| ---- | ---- | ----- |
| proof | one function compiled, drawn, and matched with a hand-written shader | started: the `xetal-shader` command makes checked, validated WGSL of a function, and a whole module for the interface flat-v1 with the entry points of X_eTaL-graphics' triangle, and the live demo draws some; not compared with a hand-written shader yet |
| dsl | the macro library, uniforms, vertex stages, branches and loops | planned |
| witness | GPU results compared with the evaluator's; Metal, Vulkan, Direct3D, OpenGL | planned |
| surface | lighting, a CRT display and moving instances in X_eTaL-graphics | planned |
| studio | the live page | planned |
| library, compute, applications | textures, noise, materials; compute shaders; use in games and 3D scenes | outlined |

## Build

Requirements: git, bash, [Rust](https://rustup.rs/) (the version in
`rust-toolchain.toml`), [`just`](https://github.com/casey/just),
[`reg-rs`](https://github.com/softwarewrighter/reg-rs), `sw-checklist`
and `sw-markdown-checker`. No GPU is needed.
`just serve` needs `basic-http-server`.

```bash
git clone https://github.com/softwarewrighter/X_eTaL-shaders
cd X_eTaL-shaders
just toolchain     # X_eTaL and its sibling repositories at pinned commits, into work/
just test          # the crates and libraries
just gate          # every check
just pages         # the live demo, into pages/
just serve         # on this machine: http://localhost:8137/
```

The crates build only after `just toolchain`: they use X_eTaL-gpu's and
X_eTaL's own crates from `work/`. `just` alone lists the recipes.

## Tour

After [building](#build), `scripts/xs` runs the `xetal-shader` command. A
shader is a function of an X_eTaL library, and each of its parameters is
given a shape: `p:2` is a vector of two Floats, `t:` is one Float.

Can it be a shader?

```
$ scripts/xs check examples/live/Live.xtl --function r_ings --params "p:2 t:"
examples/live/Live.xtl: r_ings: in the shader profile
```

Write it as WGSL (`--out FILE` writes a file):

```
$ scripts/xs compile examples/live/Live.xtl --function r_ings --params "p:2 t:"
fn rings(p: vec2<f32>, t: f32) -> vec3<f32> {
    let mul_3 = 0.5 * vec2<f32>(cos(0.5 * t), sin(0.8 * t));
    let mul_4 = 3.0 * t;
    let sub = p - mul_3;
    let sub_3 = p - -mul_3;
    let sin_3 = sin(24.0 * sqrt(dot(sub_3, sub_3)) - mul_4);
    let add = sin(24.0 * sqrt(dot(sub, sub)) - mul_4) + sin_3;
    return pow2(0.5 + 0.25 * add) * vec3<f32>(0.3, 0.8, 1.0);
}

fn pow2(x: f32) -> f32 {
    let x2 = x * x;
    return x2;
}
```

See each step beside the WGSL it became (a step with none is part of
another, or not needed):

```
$ scripts/xs inspect examples/live/Live.xtl --function r_ings --params "p:2 t:" --ir
%p = input f32 [2]                            p: vec2<f32>
%t = input f32 []                             t: f32
%l = const f32 [] 0.8
%mul = map mul %l %t                          0.8 * t
%sin = map sin %mul                           sin(0.8 * t)
%l_2 = const f32 [] 0.5
%mul_2 = map mul %l_2 %t                      0.5 * t
%cos = map cos %mul_2                         cos(0.5 * t)
%cat = concat %cos %sin                       vec2<f32>(cos(0.5 * t), sin(0.8 * t))
%mul_3 = map mul %l_2 %cat                    let mul_3 = 0.5 * vec2<f32>(cos(0.5 * t), sin(0.8 * t));
%l_3 = const f32 [] 3.0
%mul_4 = map mul %l_3 %t                      let mul_4 = 3.0 * t;
...
```

A function that cannot be a shader is refused, with every reason found:

```
$ scripts/xs check tests/compile-fail/two-things.xtl --function s_cale --params "x:3"
tests/compile-fail/two-things.xtl: s_cale: %div: division by zero: the divisor is 0
tests/compile-fail/two-things.xtl: s_cale: %r_2: the number 1e300 is too large for a shader's f32 (at most 3.4028235e38)
```

With an interface, `compile` writes a whole module: the entry points a
pipeline asks for, around the function ([`interfaces/`](interfaces/README.md)).
With `--out DIR` it writes the module and two JSON files that describe it.

```
$ scripts/xs compile examples/triangle/Triangle.xtl --interface flat-v1 --fragment c_olor
// flat-v1 (version 1), written by xetal-shader from examples/triangle/Triangle.xtl, function c_olor.

struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) color: vec3<f32>,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
};
...
```

`scripts/xs --help` has the parameter syntax and the exit codes;
[`docs/shader-profile.md`](docs/shader-profile.md) says what a shader may
contain.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
