# Asks for X_eTaL-graphics

What this repository needs from X_eTaL-graphics so that its renderer
can draw with compiled shaders, in the family's form (X_eTaL-overview
`docs/process.md`). Nothing here blocks before Saga 4 step 5. At
e6f6702 every shader is compiled in with `include_str!`.

| # | Status | Kind | Ask | Needed by | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| GR1 | not yet taken | feature | a pipeline made from WGSL given at run time, checked against its interface first, for the flat triangles (`Triangle::flat`) and then the lit meshes | Saga 4 step 5 | this repository's own offscreen harness, for tests only |
| GR2 | not yet taken | feature | agree the interfaces `flat-v1`, `surface-v1`, `instanced-v1` and `post-v1` as versioned contracts (docs/plan.md S10): what each pipeline gives a shader and expects back | Sagas 1 and 4 | `interfaces/flat-v1.xtln`, written here from triangle.wgsl and triangle.rs at `GRAPHICS_COMMIT`; its module reflects as triangle.wgsl does (Naga). May change when agreed |
| GR3 | not yet taken | feature | a shader as a resource of the facade: load one from its artifacts, set it on a mesh, change its uniforms, release it (the research proposes `gx:s_haderLoad!`, `gx:s_haderSet!`, `gx:u_niforms!`) | X_eTaL programs drawing with their own shaders | none |
| GR4 | not yet taken | docs | its plan's research track lists "X_eTaL to WGSL shader generation": point it here | one owner for the work | none needed |

## Offers

- Its own `brdf`, rewritten in X_eTaL and compiled, as a check on both
  (Saga 4 step 2).
