Saga 3 step 4: idioms. The emitter writes WGSL's built-ins where X_eTaL's expression means the same.
- Candidates: '+ r_/ a * b as dot, its square root as length, division by it as normalize, the mix, clamp, reflect and smoothstep forms, a written fifth power as multiplications. Match on XIR, so it works however the X_eTaL was written.
- Each rule states when the two differ (a zero vector, fold order, infinity) and is used only where the profile allows the difference; each is proved by step 2's comparison on and off.
- `--no-idioms` gives the plain form. `inspect` says which rules fired and where.
- Measure: lines of WGSL and GPU time on the BRDF and the sphere, with and without. A rule that gains neither is not kept.
Done when the kept rules each have a measured gain and a test.
