//! Names a shader may use: not WGSL's own, and each used once.

use std::collections::HashSet;

/// WGSL's keywords and reserved words (its sections 16.1 and 16.2).
const WORDS: &str = "\
    abstract active alias alignas alignof as asm asm_fragment async attribute auto await become \
    break case cast catch class co_await co_return co_yield coherent column_major common compile \
    compile_fragment concept const const_assert const_cast consteval constexpr constinit continue \
    continuing crate debugger decltype default delete demote demote_to_helper diagnostic discard do \
    dynamic_cast else enable enum explicit export extends extern external fallthrough false filter \
    final finally fn for friend from fxgroup get goto groupshared highp if impl implements import \
    inline instanceof interface layout let loop lowp macro macro_rules match mediump meta mod \
    module move mut mutable namespace new nil noexcept noinline nointerpolation non_coherent \
    noncoherent noperspective null NULL nullptr of operator override package packoffset partition \
    pass patch pixelfragment precise precision premerge priv protected pub public readonly ref \
    regardless register reinterpret_cast require requires resource restrict return self Self set \
    shared sizeof smooth snorm static static_assert static_cast std struct subroutine super switch \
    target template this thread_local throw trait true try type typedef typeid typename typeof \
    union unless unorm unsafe unsized use using var varying virtual volatile wgsl where while with \
    writeonly yield \
    ";

/// What the emitter calls by name: a variable so named would hide it.
const CALLED: &str = "\
    abs array bool cos dot exp f32 floor floor_div floor_mod i32 log mat2x2 mat3x3 mat4x4 max min pow \
    select sin sqrt transpose u32 vec2 vec3 vec4";

/// The names taken so far.
#[derive(Debug, Default)]
pub struct Names {
    taken: HashSet<String>,
}

impl Names {
    /// `wanted`, with underscores added until it is free.
    pub fn fresh(&mut self, wanted: &str) -> String {
        let mut name = wanted.to_string();
        let listed = |name: &str| {
            WORDS
                .split_whitespace()
                .chain(CALLED.split_whitespace())
                .any(|w| w == name)
        };
        let own = |name: &str| listed(name) || is_helper(name);
        while own(&name) || self.taken.contains(&name) {
            name.push('_');
        }
        self.taken.insert(name.clone());
        name
    }
}

/// pow5, fold_add_64: the functions the emitter adds to a shader. None
/// ends in an underscore, so one added makes a name free.
fn is_helper(name: &str) -> bool {
    let numbered = |n: &str| n.starts_with(|c: char| c.is_ascii_digit());
    !name.ends_with('_')
        && (name.starts_with("fold_") || name.strip_prefix("pow").is_some_and(numbered))
}
