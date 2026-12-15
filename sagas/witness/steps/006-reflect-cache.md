Saga 3 step 6: reflect-cache (docs/plan.md S9).
- `xetal-shader reflect FILE`: the interface as JSON, from the source or from artifacts, the two the same; its schema documented, with a Rust example that makes a pipeline from it alone.
- A cache of compiled artifacts in work/ or a directory given: the key is a hash of every source file read, the interface, the target, the options, the compiler's version and the pins. A test changes each and sees a miss.
- `compile --watch`: recompile on change, the last good artifacts kept on an error (what hot reload in X_eTaL-graphics would use).
Done when nothing stale can be served in the tests.
