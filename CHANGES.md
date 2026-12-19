# Changes

Every commit, newest first, grouped by day in Pacific time, as
committed. Each line begins with the commit's time and a category
(`14:05` then `feat`, as below).

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `docs` documentation, `design` a decision
recorded, `plan` saga planning and reordering, `chore` agentrail
bookkeeping (step complete, saga archive).

## 2026-12-19

- 15:40 `chore` Saga 1 step 6 (interface) complete.
- 12:55 `feat` Interfaces (Saga 1 step 6): interfaces/flat-v1.xtln, read by X_eTaL's own .xtln reader (crates/shader-interface); compile --interface flat-v1 --fragment F writes a whole module (crates/shader-module) and, with --out DIR, NAME.interface.json and NAME.map.json, schemas in interfaces/README.md. The module made from examples/triangle reflects through Naga exactly as X_eTaL-graphics' triangle.wgsl does; the same input gives the same bytes in two directories.

## 2026-12-17

- 15:15 `chore` Saga 1 step 5 (cli) complete.
- 13:41 `feat` The xetal-shader command (Saga 1 step 5, cli): check, compile and inspect for one function of a library, run by scripts/xs; reg-rs baselines in tests/cli; a tour in the README, run by the gate. Its test on broken files found that a function calling itself ended the process: types, cycles and size are now checked before lowering (asks GP9, GP10).
- 13:41 `fix` A guard whose condition is an array is refused, as the evaluator does; it was compiled to a choice item by item, and the test that should have caught it expected nothing (ask GP11).

## 2026-12-16

- 16:01 `chore` Saga 1 step 4 (live-demo) complete.
- 16:01 `docs` The live demo is public: https://softwarewrighter.github.io/X_eTaL-shaders/, published from bdb9b75 to gh-pages. All five shaders looked at there in Chrome; the README's picture is taken from it.
- 15:49 `feat` A live demo, built and served here (Saga 1 step 4): five shaders in examples/live, compiled by crates/shader-live into web/index.html and drawn through WebGPU, each beside its X_eTaL and its WGSL. just pages, serve and publish. The README begins with its link and picture. Each function is also compared with the evaluator.
- 15:43 `chore` Saga 1 step 3 (wgsl) complete; a step for a live demo inserted after it.
- 15:41 `feat` WGSL comes out (Saga 1 step 3): crates/shader-wgsl writes a program of the profile as one readable function, with crates/wgsl-text for names, types and expressions. 46 functions recorded in tests/golden, each validated by Naga; loops are refused by name until Saga 2. The profile now turns a check known to pass into the constant it is, and the emitter refuses any other.

## 2026-12-15

- 19:35 `chore` Saga 1 step 2 (profile) complete.
- 19:29 `feat` The shader profile (Saga 1 step 2): docs/shader-profile.md defines what a shader may contain and what its numbers become, and crates/shader-profile enforces it on the lowered program, giving it in f32 and i32 or every reason it is refused. Each line of the document names its test: 36 accepted functions compared with the evaluator, 39 refusals with their exact messages. Ask GP9 added; step 3's prompt says what the profile leaves to the emitter.
- 16:21 `chore` Saga 1 step 1 (scaffold) complete.
- 16:16 `build` The repository builds and checks itself (Saga 1 step 1): pins for X_eTaL, X_eTaL-gpu, X_eTaL-graphics and X_eTaL-libraries, fetched into work/ by scripts/toolchain.sh; a Cargo workspace; the gate. crates/shader-lower: a function of a library file lowered by X_eTaL-gpu's lowering for given argument types, tested on the functions of the plan's table, the GGX BRDF included (81 values), and on what is refused. Ask GP8 added.
- 13:13 `plan` docs/plan.md: shaders as a checked profile of X_eTaL, with macros for declarations, compiled to WGSL through X_eTaL-gpu's lowering and to other targets through Naga; decisions S1 to S15; what the lowering accepts and refuses today, measured. Nine sagas: Saga 1 (proof, seven steps) active in agentrail; Sagas 2 to 5 (dsl, witness, surface, studio) written out in sagas/, started by scripts/start-saga.sh; 6 to 9 outlined. README, CLAUDE.md (AGENTS.md its symlink), LICENSE, COPYRIGHT, asks for X_eTaL, X_eTaL-gpu, X_eTaL-graphics and X_eTaL-libraries, docs/research.pdf and its text.
