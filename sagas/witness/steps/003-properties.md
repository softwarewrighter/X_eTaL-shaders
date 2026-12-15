Saga 3 step 3: properties. Random inputs, then random programs, all from a seed.
- Inputs: ordinary values, and the edges the profile names (zero vectors, values near f32's limits, equal edges). Where the profile says "the author's to avoid", those inputs are kept apart and only recorded.
- Programs: small X_eTaL functions made from the profile's constructs with shapes that fit, compiled and compared by the three witnesses; what the profile should refuse must be refused, never crash.
- A failure is shrunk to a small program and input, printed as X_eTaL that can be run, and kept as a test.
- A short run in the gate; a long one by `just fuzz`, able to run without a GPU on a many-core machine. Record one long run: seeds, count, findings.
Done when a long run is recorded and every bug it found is fixed or filed.
