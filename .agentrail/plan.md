# proof (Saga 1): one X_eTaL function, compiled, drawn, shown right

Goal: an ordinary X_eTaL function becomes validated WGSL, draws the
triangle of X_eTaL-graphics, and matches its hand-written shader.

Governing: docs/plan.md, decisions S1 to S15 and "What was measured".
X_eTaL-gpu's lowering and XIR do the front half (S4); this saga writes
the profile, the emitter, the command line, one interface and a test
harness. No macros yet (Saga 2): functions are named on the command
line.

Every step: a failing test first, `just gate`, docs and a CHANGES.md
line, a commit to `main` with `.agentrail/`, then `agentrail complete`.
A need in a sibling goes in its `docs/*-asks.md` here with the
workaround used; siblings and `work/` are never edited. A step that
needs the user stops and asks.
