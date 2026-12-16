# shader-profile

Whether a lowered X_eTaL function may become a shader, and its program
in f32 and i32. `docs/shader-profile.md` is the definition; this crate
enforces it, and its tests check the two against each other.

```rust
let lowered = shader_lower::lower(file, "l_ambert", &params)?;
let program = shader_profile::check(&lowered)?;
```

An error holds every reason found. `tests/profile/Profile.xtl` (at the
repository's root) is what is accepted, compared with the evaluator;
`tests/compile-fail/` is what is refused, with the exact messages.
