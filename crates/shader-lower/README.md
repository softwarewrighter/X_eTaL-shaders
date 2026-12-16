# shader-lower

One X_eTaL function, translated for given argument types, as a checked
program in X_eTaL-gpu's intermediate form (XIR). X_eTaL-gpu's lowering
does the work; this crate chooses the function and reports failures.

```rust
use shader_lower::{Param, lower};

let params = [Param::float("n", &[3]), Param::float("l", &[3]), Param::float("c", &[3])];
let program = lower("Light.xtl".as_ref(), "l_ambert", &params)?;
```

The file is a library, and the function one it exports (`l:l_ambert`),
taking any number of arguments. Its own imports are found beside it,
then on `XETAL_PATH`. Errors name the file, the function and the reason.
Run-time checks of a library function appear in the program as guards,
for the caller to accept or refuse.
