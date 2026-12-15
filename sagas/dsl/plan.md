# dsl (Saga 2): the macro library, and what shaders need next

Goal: a shader is a file of ordinary X_eTaL with a few `sh:` macros. It
runs in the evaluator as it stands, and compiles with no options.

Governing: docs/plan.md S1, S2, S7 and "The DSL"; X_eTaL's
docs/code-strings.md, docs/user-macro-design.md and
docs/function-design.md at the pin. Precedents: `gp:a_ccel<` (Gpu.xtlm)
and `ffi:b_ind<` (Ffi.xtlm). Steps are confirmed by Saga 1's close.

Every step: a failing test first, `just gate`, docs and a CHANGES.md
line, a commit to `main` with `.agentrail/`, then `agentrail complete`.
A need in a sibling goes in its `docs/*-asks.md` here with the
workaround used; siblings and `work/` are never edited. A step that
needs the user stops and asks.
