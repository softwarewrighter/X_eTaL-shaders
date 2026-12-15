# witness (Saga 3): shown right, not just looking right

Goal: for any compiled function, the evaluator, the interpreter in f32
and a GPU are compared automatically, and the command line is whole.

Governing: docs/plan.md S5, S6, S8, S13, S14. Steps are confirmed by
Saga 2's close.

Every step: a failing test first, `just gate`, docs and a CHANGES.md
line, a commit to `main` with `.agentrail/`, then `agentrail complete`.
A need in a sibling goes in its `docs/*-asks.md` here with the
workaround used; siblings and `work/` are never edited. A step that
needs the user stops and asks.
