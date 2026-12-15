Saga 2 step 1: macro-design (docs/plan.md S2, S7, "The DSL"). Write docs/dsl.md and have the user confirm it before any macro is written.
- For each of f_ragment<, v_ertex<, s_hader< and u_niform<: what it takes (a code string c"..." or c#"..."#, or a named function), its `## takes:` contract, and exactly what it expands to. The expansion is ordinary X_eTaL: the function, and a declaration the compiler can find in Core without reading macro text. Try each expansion by hand with bin/xetal and with the lowering first.
- What the evaluator does with a file of declarations: it must run, and the functions be callable.
- What fails when a macro is used wrongly, at which tool (lint, expansion, compile), and the message.
- Functions of three or more arguments: how they are declared and called, by X_eTaL's docs/several-arguments.md.
- Three whole example files in the proposed notation: the triangle, a lit surface with two uniforms, a two-stage shader. Alternatives considered and why not.
- The guard question (S7): whether an opt-in paints a failed guard magenta.
STOP and ask the user to confirm or change the notation. Record the decisions in docs/plan.md.
Done when the user has confirmed docs/dsl.md.
