# Asks for X_eTaL-gpu

What this repository needs from X_eTaL-gpu, whose lowering and IR it
uses at `GPU_COMMIT` (docs/plan.md S4), in the family's form
(X_eTaL-overview `docs/process.md`). Each was found on 2026-12-15 by
calling `lower_function` at X_eTaL-gpu 9766314.

| # | Status | Kind | Ask | Needed by | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| GP1 | not yet taken | refactor | `components/lower` and `components/xir` kept building on the X_eTaL that X_eTaL-graphics and X_eTaL-extensions pin (c8b09e7a today: it does), and their public functions treated as an API with a second user | Saga 1 on | `GPU_COMMIT` moved only after a trial build |
| GP2 | not yet taken (its own G9 asks X_eTaL the same) | feature | a tuple result as several program outputs: `{ p c -> ((p c_at 0.0 1.0), c) }` is refused with "the function gives a tuple, which the device cannot return" | vertex stages (Saga 2 step 5) | `xetal-shader compile --vertex` is refused, naming this ask; the interface's default vertex stage is used. one lowering per component, through a wrapper `{ p c -> (a, b) := p f c` newline `a }`, which lowers; common work is then merged here |
| GP3 | not yet taken | feature | map operations for `a_tan`, `t_anh`, `e_rf` and `c_eiling`: each refused as "outside the subset the device runs" | environment lookups, tone curves, patterns (Sagas 4 and 6) | `c_eiling` as `n_eg f_loor n_eg x`; none for the others |
| GP4 | not yet taken | feature | an opaque operation: a named function the caller registers, with its result type, kept in XIR as a call and given meaning by the backend (texture sampling, screen-space derivatives) | textures and derivatives (Saga 6) | `surface-v1` receives the texture's color as an input, already sampled |
| GP5 | not yet taken | feature | `lower_function_regions` without starting a thread (or with the caller choosing), so that it runs in a browser | Saga 5 step 3 | to be tried there: the 64 MB stack may not be needed for functions of a shader's size |
| GP6 | not yet taken | feature | source lines from `lower_function`: every value it makes is recorded as "the accelerated function", and a refusal has no line | the source map and errors (Saga 1 step 5, Saga 2 step 7) | the function's name only, until then |
| GP7 | not yet taken (supports X_eTaL-extensions' E12) | feature | a WGSL compute backend for XIR, on a wgpu device the caller gives | Saga 7 | none needed before it |
| GP8 | not yet taken | feature | `lower_function` told which file its text is from (and which libraries to search), as `xetal_program::load_with` is. Today it loads under the name `gp:a_ccel<`, so imports are looked for in the current directory and on `XETAL_PATH` only | a shader that is a program with neighbors and macros (Saga 2 step 3) | a library file imported by its full path |
| GP9 | not yet taken | bug | an Int known from a shape does not mix with a Float: `{ x -> x * t_ally x }` on Floats lowers (the Int becomes a Float constant), where the evaluator says `type-mismatch` | the evaluator is our specification, and here the compiler accepts what it refuses; the profile cannot see it, as the program holds only the Float | the program is checked by X_eTaL's own `xetal-types` before it is lowered (crates/shader-lower/src/source.rs) |
| GP10 | not yet taken | bug | a function that calls itself (`l:f_ := { x -> l:f_ x }`, or two that call each other) overflows the lowering's stack and ends the whole process, where its documentation says recursion is refused; so does a chain of about 8000 nested operations | no input should crash `xetal-shader`, nor a page that compiles in the browser (Saga 5) | a cycle among the functions used is found in Core first, and their size is limited to 10,000 operations (crates/shader-lower/src/source.rs) |
| GP11 | not yet taken | bug | a guard whose condition is an array (`{ x -> x > 0.5 ? x` newline `0.0 }` on a vector) lowers to a `select` item by item, where the evaluator says `not-a-scalar: a condition must be a single value` | the compiler accepts what the specification refuses | refused in the profile (crates/shader-profile/src/edges.rs), and with it the first position of `w_here`, which uses the same operation |

## Offers

- The WGSL spelling of every XIR map, reduction and structural
  operation, with tests (Saga 1 step 3), as the start of GP7.
- A test set of shader-shaped functions for the lowering.
