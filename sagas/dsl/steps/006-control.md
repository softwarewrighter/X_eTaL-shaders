Saga 2 step 6: control (docs/plan.md, Traps). Branches and counted loops from the lowering's regions.
- Predicated operations and select: `select` when both sides are cheap and safe, `if` otherwise; the rule written in the profile. A side that would divide by zero is not evaluated.
- `p_ower` with a static count: a WGSL `for` (or written out when short; the limit a constant with a reason). A count known only at run time needs a declared maximum: refuse it without one.
- Region bodies are nested XIR programs: the profile's checks (literals, guards) go inside them, proved by a compile-fail test in each.
- WGSL's rule that derivatives need uniform control flow: note in the profile where Saga 6 must check it.
- examples/sphere/: a sphere ray marched with p_ower, its picture checked against the evaluator at a grid of pixels.
Done when the GGX function of docs/plan.md's table and the sphere both compile, and the sphere's picture agrees.
