Saga 2 step 4: uniforms (docs/plan.md S9). sh:u_niform<: a value the host sets between frames.
- A uniform has a name, a type and shape, a default, and a range where it makes sense (the studio's sliders, Saga 5). In the evaluator it is its default, or a value given for a test.
- The WGSL uniform structure with WGSL's layout rules (a 3-vector aligned to 16 bytes, matrices by columns); offsets, sizes and defaults in interface.json. A test computes offsets through Naga's layouter and compares.
- The harness sets uniforms from interface.json alone.
- An example with time and a color as uniforms, drawn at three times.
Done when a test changes each kind of uniform and the pixels follow.
