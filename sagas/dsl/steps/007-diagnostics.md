Saga 2 step 7: diagnostics (asks GP6, X1; docs/plan.md S7). An error says which line of X_eTaL is at fault.
- If GP6 has landed, use its lines. If not, find the construct from the loaded program's Core spans here, through the same crates, and say "near" when it is only the statement.
- The form of X_eTaL's own errors (error[kind], the place, the line, what to do); a construct outside the profile names its section of docs/shader-profile.md.
- A refused guard shows its message, the library function it came from and the call that led there.
- The magenta opt-in, if the user confirmed it in step 1.
- NAME.map.json by line; a Naga error, which would be our bug, is reported with the WGSL and the X_eTaL line.
Done when every baseline in tests/compile-fail/ names a file and a line.
