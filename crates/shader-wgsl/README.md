# shader-wgsl

A program of the shader profile as one readable WGSL function.

```rust
let lowered = shader_lower::lower(file, "l_ambert", &params)?;
let program = shader_profile::check(&lowered)?;
let wgsl = shader_wgsl::function("l_ambert", &program)?.to_string();
```

```wgsl
fn lambert(n: vec3<f32>, l: vec3<f32>, c: vec3<f32>, a: f32) -> vec3<f32> {
    return c * (a + (1.0 - a) * max(0.0, dot(n, l)));
}
```

- The name loses the underscore that marks a function in X_eTaL.
  Parameters keep the names they are given, with an underscore added to
  one that is WGSL's own (`from_`).
- Operations that only move items become swizzles and constructors. A
  value used several times, or long, becomes a `let`, named after its
  operation.
- `floor_div`, `floor_mod`, `pow5` and the like are added below the
  function when it uses them: WGSL has none with X_eTaL's meaning.
- A branch without a loop computes both cases and selects one. Loops
  (`p_ower`, `e_ach`) are refused for now.

The WGSL of every tested function is in `tests/golden/`, each validated
by Naga. After a change that is meant, record it with
`XETAL_BLESS=1 cargo test -p shader-wgsl` and read the differences.
