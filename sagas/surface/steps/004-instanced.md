Saga 4 step 4: instanced (docs/plan.md S10). instanced-v1: motion from a number and a time.
- X_eTaL-graphics' demos/03-instancing.xtl computes every cube's row each frame in the evaluator and sends it. Write the same motion as one X_eTaL function from an instance's number and the time to its transform and color, the number in f32 and i32 range and said so.
- The same function applied over all instances by the evaluator gives the rows the demo sends: compare them at several times.
- In the harness: 100, 10,000 and 100,000 cubes; bytes sent a frame, GPU time, against uploading the rows.
- When motion depends on its own past it cannot be done this way: say so, and leave it to Saga 7.
Done when the pictures of the two ways agree and the costs are recorded.
