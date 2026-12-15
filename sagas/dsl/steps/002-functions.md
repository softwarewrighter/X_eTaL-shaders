Saga 2 step 2: functions (docs/plan.md "The DSL"; ask L1). libs/Shader/src/Shader.xtl: d_ot, c_ross, l_ength, n_ormalize, r_eflect, r_efract, m_ix, c_lamp, s_tep, s_moothstep.
- Each an X_eTaL definition on single vectors or values, with `##` documentation and `## >>` examples the gate runs, its type pinned in types.rgt, its argument order chosen by X_eTaL's docs/function-design.md and the reason given.
- No run-time guards (S7). Say in each one's documentation what happens at the edges (a zero vector normalized, equal edges in s_moothstep) in the evaluator and in WGSL.
- Where X_eTaL-libraries has the same function (Vector3), a test that they agree on ordinary input, through its batch form.
- Each compiles through the emitter as plain arithmetic. Emitting WGSL's built-ins instead is Saga 3 step 4.
Done when the ten are documented, tested in the evaluator, and compile.
