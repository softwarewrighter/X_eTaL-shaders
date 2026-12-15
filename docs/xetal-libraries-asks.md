# Asks for X_eTaL-libraries

What this repository needs from X_eTaL-libraries, in the family's form
(X_eTaL-overview `docs/process.md`).

| # | Status | Kind | Ask | Needed by | Workaround |
| - | ------ | ---- | --- | --------- | ---------- |
| L1 | not yet taken | refactor | Vector3's arithmetic apart from its checks, so that one definition serves the CPU and a shader. Today `l:d_ot` checks shapes (which fold away) and that its arguments and result are finite (which cannot: three run-time guards a call, and a shader has no way to stop) | any shader using Vector3 | `libs/Shader` has its own single-vector functions with no run-time guards |

## Offers

- Colors, procedural noise and signed distance functions from Saga 6,
  once something other than a shader wants them.
