# The shader profile

A shader is an ordinary X_eTaL function, with ordinary X_eTaL's
meaning. This page says which functions can be one and what their
numbers become. A function outside the profile is refused while
compiling, with every reason found; nothing is dropped, changed or
computed on the CPU instead.

The last column names the test of each line: a function of
`tests/profile/Profile.xtl`, whose result in f32 and i32 is compared
with the evaluator's, or a file of `tests/compile-fail/`, which holds
the exact message. The gate fails if a line has no test or a test no
line. "WGSL" and a number is a section of the
[WGSL specification](https://www.w3.org/TR/WGSL/) (read 2026-12-15).

Three words say who answers for a case:

- **defined**: the shader gives what the evaluator gives, within f32's
  precision.
- **refused**: a compile error.
- **yours to avoid**: the compiler cannot know, and the shader's result
  there is unspecified, where the evaluator would stop or give a
  number only f64 holds. Write the function so it does not happen.

## What a shader may contain

The shapes of the arguments are fixed by the shader's interface, and
every other shape follows from them while compiling.

| X_eTaL | In a shader | Test |
| ------ | ----------- | ---- |
| `+ - * /` | yes, item by item, one value extending to all | `a_rithmetic` |
| `m_ax m_in n_eg a_bs` | yes | `e_xtremes` |
| `e_xp l_og s_qrt s_in c_os` | yes | `e_lementary` |
| `= != < <= > >=`, `&`, `\|` | yes, giving Bools | `c_omparisons` |
| `n_ot`, a Bool argument | yes | `b_oolean` |
| `c_at` | yes | `j_oined` |
| `t_ake d_rop` | yes, a count within the length | `p_arts` |
| `r_eshape r_avel` | yes, to a shape known while compiling | `r_eshaped` |
| `o_\` | yes | `t_ransposed` |
| `o_-` | yes, by an amount known while compiling | `r_otated` |
| `t_able` | yes, with an arithmetic function | `t_abled` |
| `r_/` with `+ * m_ax m_in`, along an axis or not | yes | `a_long` |
| `s_hape t_ally` | yes: numbers known while compiling | `s_hapes` |
| `cond ? a`, then the other case | yes, the condition one Bool; both cases may be computed and one is selected | `b_ranch` |
| `p_ower` | yes, a count known while compiling | `l_oop` |
| `e_ach` | yes, over the single numbers of a vector | `e_achItem` |

| X_eTaL | Why not | Test |
| ------ | ------- | ---- |
| a condition that is an array | a branch is taken or not; use `m_ax`, `m_in` or `e_ach` | `branch-array` |
| `p_ower` with a count from the caller | not yet: later, with a written bound | `loop-count` |
| `r_/` with another function | not yet | `fold-minus` |
| `s_\` (a running fold) | not yet | `scan` |
| `a_tan` | not yet (asked of X_eTaL-gpu) | `arctangent` |
| `t_anh` | not yet; write it with `e_xp` | `hyperbolic` |
| `e_rf` | WGSL has none | `error-function` |
| `c_eiling` | not yet; `n_eg f_loor n_eg x` is the same | `ceiling` |
| `w_here` | its length depends on the data | `where` |
| `s_ort` | not yet | `sort` |
| a function that calls itself | a shader cannot; use a fold, or `p_ower` with a known count | `recursion` `recursion-mutual` |
| `r_oll!` | a shader has no source of chance; pass a seed | `random` |
| `[]TS` and the other ways to ask the system | a shader has no system; pass the time | `clock` |
| a tuple as the result | a function gives one array; join the parts with `c_at`, or write a function for each | `tuple` |
| text as the result | a shader has no text | `text` |
| a function as the result | usually an argument is missing from the interface | `function` |
| an Int where a Float is needed, or any other type error | an error in X_eTaL too; write `f_loat t_ally x` | `count-as-float` `self-application` |
| two shapes that do not agree | an error in X_eTaL too | `mixed-shapes` |
| an array of more than 2047 items | the most WGSL promises to build (WGSL 2.4) | `big-array` |

When several things are wrong, each is reported, once:

| X_eTaL | Reported | Test |
| ------ | -------- | ---- |
| a number too large and a division by zero | both | `two-things` |

## Checks

X_eTaL stops at an error; a shader cannot. A check (`[]P_ANIC` in a
branch, as libraries write them) is never left out:

| The check | In a shader | Test |
| --------- | ----------- | ---- |
| its answer is known while compiling, and it passes | defined: it is not needed | `k_nownCheck` |
| its answer is known, and it fails | refused, with its message | `guard-known` |
| its answer depends on the arguments | refused, with its message | `guard` |
| the same, inside a library's function | refused: use a function without the check | `guard-library` |

## Numbers

### Float is f32

X_eTaL's Float is f64. WGSL's f32 has about 7 digits and reaches
3.4e38 (WGSL 15.7.1); WGSL gives the accuracy of each operation
(15.7.4) and may treat numbers below 1.2e-38 as 0 (15.7.2).

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| a number f32 rounds, as 0.1 | defined, rounded | `r_ounds` |
| a written number f32 cannot hold, as 1e300 | refused | `number-too-big` |
| a written number f32 would make 0, as 1e-50 | refused | `number-too-small` |

### Int is i32

X_eTaL's Int is i64 and stops on overflow. WGSL's i32 wraps (6.2.3).
Int and Float do not mix, in X_eTaL or here: `f_loat` and `f_loor`
convert. A written `2` is either, as needed.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| Int arithmetic within i32 | defined | `i_nts` |
| a written Int outside i32 | refused | `int-too-big` |
| an overflow of constants | refused | `constant-int-overflow` |
| `f_loat` | defined; above 16777216 it may round | `w_iden` |
| `f_loor` | defined, downward; the emitter writes `floor`, as WGSL's `i32(x)` goes toward 0 (15.7.6); beyond i32 yours to avoid | `f_loored` |
| rounding up | defined, as `n_eg f_loor n_eg x` | `c_eilingOf` |
| an Int with a Float | refused | `mixed-kinds` |

An overflow at run time is yours to avoid.

### Floored division

`d_iv` and `m_od` round down, and the remainder takes the divisor's
sign. WGSL's `/` and `%` round toward 0, and the remainder takes the
dividend's (8.8). The emitter writes the floored form.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `-7 d_iv 2` is -4, `-7 m_od 3` is 2 | defined | `f_looredDivision` |
| a negative divisor: `7 d_iv -2` is -4, `7 m_od -3` is -2 | defined | `n_egativeDivisor` |

### Division by zero

X_eTaL stops. WGSL refuses a constant one; at run time a Float gives
an unspecified value (15.7.2), an Int the dividend, or 0 for `%` (8.8).

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `x / 0.0` | refused | `float-by-zero` |
| `i m_od 0` | refused | `int-by-zero` |
| the same inside a loop | refused | `zero-in-loop` |
| a divisor that is 0 at run time | yours to avoid | `r_eciprocal` |
| a unit vector of what may be 0 | defined, with a least length as in this example | `s_afeUnit` |

### Infinity, NaN and the edges of functions

X_eTaL stops at `s_qrt` of a negative number and at `l_og` of 0 or
less; `e_xp` gives infinity when too large. A WGSL compiler may assume
that neither infinity nor NaN occurs (15.7.2), so a test for them
proves nothing, and `m_ax` does not remove them.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `s_qrt -1.0`, or another constant that is not a number | refused | `constant-root` |
| `l_og 0.0`, or another infinite constant | refused | `constant-log` |
| a constant too large for f32, as `e_xp 100.0` | refused | `constant-overflow` |
| too large at run time | yours to avoid | `g_rows` |

### Powers

`x ^ y` with a negative x is defined in X_eTaL for a whole y. WGSL's
`pow` has no negative x at all (17.5.46), so the emitter multiplies
when the exponent is a whole number known while compiling.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `x ^ 3.0`, any x | defined | `w_holePower` |
| `x ^ y`, x above 0 | defined | `r_ealPower` |
| a negative number to a power that is not known, or not whole | refused | `negative-base` |

A base that is negative at run time, with such a power, is yours to
avoid.

## Arrays

### Positions count from 1

WGSL counts from 0; the emitter subtracts 1.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `1 s_elect x` | defined: the first | `f_irstIsOne` |
| position 0 | refused | `position-zero` |
| a position past the end | refused | `position-past` |
| the same, computed from constants | refused | `position-computed` |
| the same, inside a loop | refused | `position-in-loop` |
| a position from the arguments | defined within the array; outside it yours to avoid (WGSL 8.5.1: an unspecified value) | `r_unTimePosition` |

### A matrix is rows first

X_eTaL's `2 3 r_eshape` fills row 1, then row 2. A WGSL matrix is
made of columns (6.2.7, 17.1.2). The meaning is X_eTaL's; the emitter
and the interface file answer for the order of the numbers.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `2 s_elect m` | defined: the second row | `r_owIsFirst` |
| `m '+ '* i_nner p` | defined: each row with p | `m_atrixPoint` |
| `p '+ '* i_nner m` | defined: p with each column | `p_ointMatrix` |
| `a '+ '* i_nner b` | defined | `m_atrixMatrix` |

### A fold goes from the right

`'+ r_/ x` adds the last two items first, and the emitter writes it
so, or as WGSL's `dot` for a sum of products. A WGSL compiler may
reorder a sum (15.7.5), and `dot` promises only the accuracy of one
(15.7.4.1). So a fold agrees with the evaluator within a tolerance,
not bit for bit.

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| `'+ r_/ x` | defined, within the tolerance | `f_old` |

### Empty arrays

WGSL has none (6.2.9).

| Case | In a shader | Test |
| ---- | ----------- | ---- |
| an empty array, anywhere in the function | refused | `empty-result` |
| a fold of one | refused | `fold-empty` |
