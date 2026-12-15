Saga 1 step 6: triangle (docs/plan.md S11, S13, S14). Draw with a compiled shader and compare.
- A crate, shader-gpu: an offscreen wgpu harness for tests only (S11): an adapter or a clear skip, a pipeline from a module and its interface.json, a small render, its pixels read back, PNG comparison with a tolerance. No window, no scene, no facade.
- examples/triangle/: the fragment color of X_eTaL-graphics' triangle as an X_eTaL function. Drawn through the harness with the compiled module and with work/graphics' triangle.wgsl unchanged, same vertices and size: the two pictures equal, the largest difference reported. Where a pixel differs, say why.
- examples/gradient/: a color computed from position (the research's first demonstration), its picture checked against the evaluator's values at a grid of pixels.
- Run on Metal here; on Linux with llvmpipe or a GPU if that machine is reachable, else say it was not. Record host, adapter and result in docs/platforms.md.
- The README shows both pictures (images/), with the command that made each.
Done when the gate draws the triangle both ways and fails if they differ.
