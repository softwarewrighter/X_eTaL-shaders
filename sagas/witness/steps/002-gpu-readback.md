Saga 3 step 2: gpu-readback (docs/plan.md S13). Numbers back from the GPU, and `xetal-shader test FILE`.
- A compute wrapper around any compiled function: N sets of arguments in a storage buffer, N results in another, read back.
- The three witnesses: the evaluator (f64), the XIR interpreter with f32 types, the GPU. A table for each function: the largest absolute and relative difference between each pair, and the input that gives it.
- Tolerances: stated per function with a default, in units in the last place near the result's size; a widened one carries its reason. Ints and Bools exact.
- `test` without an adapter runs the first two, says the third was skipped, and exits as documented.
Done when every example and every libs/Shader function is compared in the gate.
