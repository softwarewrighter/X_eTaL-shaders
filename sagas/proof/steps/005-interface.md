Saga 1 step 5: interface (docs/plan.md S9, S10; asks GR2, GP6). flat-v1, the shader module and the three artifacts.
- interfaces/flat-v1.xtln, describing what X_eTaL-graphics' triangle pipeline gives and expects: work/graphics/shaders/wgsl/triangle.wgsl and crates/graphics-scenes/src/triangle.rs at GRAPHICS_COMMIT. Read by X_eTaL's xetal-xtln crate; if .xtln cannot say something cleanly, record what and choose with the user. Format documented in interfaces/README.md.
- Crates: shader-interface (reads one; gives parameter types and the stage's inputs, outputs, locations, built-ins) and shader-module (entry points around lowered functions; S4: only what XIR does not model).
- `compile --interface flat-v1 --fragment NAME`: a whole WGSL module. The stage not given is the interface's default. Structures and attributes are the compiler's; X_eTaL never sees them.
- Artifacts: NAME.wgsl, NAME.interface.json (a versioned schema, documented), NAME.map.json (as fine as the lowering allows: the function until ask GP6 lands). Same input and pins, same bytes: a test compiles twice in different directories.
- A function whose result does not fit the interface is refused, saying what was wanted and what it gives.
Done when a color function in X_eTaL compiles to a module with the same entry points, locations and types as triangle.wgsl, checked through Naga's reflection of both.
