# surface (Saga 4): compiled shaders in X_eTaL-graphics' renderer

Goal: X_eTaL lighting on X_eTaL-graphics' meshes, a CRT on its
finished picture, and motion computed on the GPU instead of sent to it.

Governing: docs/plan.md S9 to S11; docs/xetal-graphics-asks.md. Its
hand-written WGSL is the reference, never edited from here. Steps 1 to
4 use this repository's harness; step 5 waits for asks GR1 and GR2.
Steps are confirmed by Saga 3's close.

Every step: a failing test first, `just gate`, docs and a CHANGES.md
line, a commit to `main` with `.agentrail/`, then `agentrail complete`.
A need in a sibling goes in its `docs/*-asks.md` here with the
workaround used; siblings and `work/` are never edited. A step that
needs the user stops and asks.
