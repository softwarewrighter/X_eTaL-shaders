Saga 2 step 3: entry-points. sh:f_ragment<, sh:v_ertex< and sh:s_hader< in libs/Shader/src/Shader.xtlm, as docs/dsl.md settled them.
- The compiler reads the declarations from the loaded program: `xetal-shader check FILE` and `compile FILE` need no function or interface named; naming them still works for a plain function.
- A file with several shaders: each is listed and compiled; one can be chosen.
- The expansion's tests (`xetal expand` baselines), the contract lints, and each wrong use from docs/dsl.md with its message.
- The same file run by bin/xetal: its functions called in a test.
- examples/triangle and examples/gradient rewritten with the macros, their pictures unchanged.
Done when both examples compile with `xetal-shader compile FILE` alone.
