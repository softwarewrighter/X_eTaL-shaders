Saga 1 step 4: cli (docs/plan.md "The tools", S8). The xetal-shader command: check, compile, inspect.
- `check FILE --function NAME --params "n:3 l:3 c:3"`: in the profile or not; every reason found, not only the first, where the lowering allows it. `compile ... --target wgsl [--out FILE]`. `inspect ... --ir`: the XIR and the WGSL side by side by value. Other targets are Saga 3: refused by name, with what is available.
- The parameter syntax covers one value, vectors, matrices, Int and Bool; a wrong one is an error with an example.
- Errors go to stderr, exit codes are 0, 1 (the program is at fault) and 2 (the command is). No panic on any input: a test feeds it broken files.
- reg-rs baselines for the help text, each subcommand and tests/compile-fail/.
- README gains a short tour with real output.
Done when the tour's commands run as written in a fresh clone.
