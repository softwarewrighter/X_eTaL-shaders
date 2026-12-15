Saga 3 step 1: cpu-render. `xetal-shader render FILE --cpu --size WxH --out FILE.png`: the picture by the X_eTaL evaluator.
- The interface says what a fragment receives at each pixel (position, interpolated values of a full-screen or given triangle); the evaluator applies the shader's function to them, many pixels a run, not one process a pixel.
- Measure it: pixels a second for the examples. Choose a default size that finishes quickly and say what larger ones take. Processes in parallel if it helps.
- The conversion from color to PNG bytes is the same code as the GPU path's.
- Never used as a substitute for --gpu: without an adapter, --gpu is an error (S8).
Done when every example has a CPU picture in the gate at a small size.
