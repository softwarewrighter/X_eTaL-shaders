Saga 1 step 3: wgsl (docs/plan.md S3, S5, S6). The emitter: a checked XIR program to one WGSL function.
- A crate, shader-wgsl: XIR types to WGSL types by S3's table; maps, reductions (written out inline, in X_eTaL's fold order), select, lookup by written positions (swizzles where they are), take, drop, concat, reshape, transpose, matmul (the matrix order of the profile), casts. Branch and loop regions are Saga 2 step 6: refuse them by name for now.
- Readable output: X_eTaL's names kept where XIR has them, a value used once written into its expression, vectors as vectors and not component by component, deterministic text. The Lambert function should read much like the one in docs/research.txt (section 6).
- Every output is parsed and validated by Naga in the tests. Baselines of the WGSL for each function of "What was measured" that lowers without regions; read each before committing it.
- WGSL's reserved words and name clashes handled; a test uses a parameter named as one.
Done when every such function gives valid WGSL whose text is committed as a baseline.
