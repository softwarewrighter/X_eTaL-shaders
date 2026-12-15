Saga 4 step 1: surface-v1 (docs/plan.md S10; ask GR2). The interface for the color of a lit surface.
- Read lit.wgsl, instanced.wgsl, lib/shade.wgsl and lib/lights.wgsl at GRAPHICS_COMMIT (move the pin first if X_eTaL-graphics has changed them). The narrowest useful contract: a function from base color (already sampled), unit normal, unit light direction, unit view direction and surface (metallic, roughness, alpha, kind) to a color, in the place of `brdf`; the renderer keeps textures, shadows, the light list and fog.
- The compiled result is a WGSL function to be put in a larger module, as well as a whole module: say how names are kept from clashing.
- Lambert in X_eTaL through it, on a lit sphere and cube in the harness.
- Agree the contract with X_eTaL-graphics through the user; write down what is settled.
Done when Lambert draws through surface-v1 and GR2's row says what was agreed.
