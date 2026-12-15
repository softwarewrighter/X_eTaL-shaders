Saga 5 step 3: compiler-wasm (ask GP5; docs/plan.md, Traps). The compiler running in the browser.
- The lowering built for wasm32 on 2026-12-15 but was not run. Find what it needs at run time: files (give it the sources in memory), environment variables, and the thread `regions` starts, which a browser refuses.
- If GP5 has not landed, try the lowering without that thread in a worker with a larger stack; if neither works, say so and give the user the choices.
- In a web worker, so the page stays responsive; stopped after a time limit.
- The same WGSL, byte for byte, as the command line for every example: a test.
- The WASM's size recorded, and what it adds to the page's first load.
Done when every example compiles in a browser to the same bytes.
