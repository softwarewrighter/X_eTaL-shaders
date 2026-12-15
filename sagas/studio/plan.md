# studio (Saga 5): the live page

Goal: X_eTaL beside the shader it becomes and the picture it draws, in
a browser; first precompiled, then edited live.

Governing: docs/plan.md S14, S15. The sibling live sites' look, footer
and publishing (a local build, the gh-pages branch). Rust, Yew, WASM,
wgpu on WebGPU. Steps are confirmed by Saga 4's close.

Every step: a failing test first, `just gate`, docs and a CHANGES.md
line, a commit to `main` with `.agentrail/`, then `agentrail complete`.
A need in a sibling goes in its `docs/*-asks.md` here with the
workaround used; siblings and `work/` are never edited. A step that
needs the user stops and asks.
