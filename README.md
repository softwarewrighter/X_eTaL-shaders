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

This repository is to compile such functions to shaders. The language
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

**Planned; nothing built yet.** The plan is
[`docs/plan.md`](docs/plan.md). Trials behind it showed that
X_eTaL-gpu's translator already accepts the functions a shader needs
(diffuse light, a physically based material, a ray march), and what it
does not.

| Part | What | State |
| ---- | ---- | ----- |
| proof | one function compiled, drawn, and matched with a hand-written shader | next |
| dsl | the macro library, uniforms, vertex stages, branches and loops | planned |
| witness | GPU results compared with the evaluator's; Metal, Vulkan, Direct3D, OpenGL | planned |
| surface | lighting, a CRT display and moving instances in X_eTaL-graphics | planned |
| studio | the live page | planned |
| library, compute, applications | textures, noise, materials; compute shaders; use in games and 3D scenes | outlined |

## Build

Requirements (planned with the first step): git, bash,
[Rust](https://rustup.rs/), [`just`](https://github.com/casey/just),
[`reg-rs`](https://github.com/softwarewrighter/reg-rs),
`sw-checklist` and `sw-markdown-checker`. X_eTaL and the sibling
repositories are fetched at pinned commits into `work/`. A GPU is
needed only to draw; the rest runs without one.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
