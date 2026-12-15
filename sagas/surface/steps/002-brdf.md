Saga 4 step 2: brdf. X_eTaL-graphics' GGX BRDF in X_eTaL.
- examples/brdf/: the `brdf` function of lib/shade.wgsl written as X_eTaL reads best, each term named and documented (Lambert, Fresnel, distribution, geometry), not transliterated.
- Against the original on the GPU: 100,000 seeded inputs through the readback wrapper, both functions in one module; the largest difference and where. Then a grid of spheres over metallic and roughness, both ways, the difference picture.
- Against the evaluator by the three witnesses.
- A difference is explained: ours, theirs or precision. A bug in theirs is a row in docs/xetal-graphics-asks.md.
Done when the two agree within a stated tolerance over the inputs.
