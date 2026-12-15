Saga 3 step 5: targets (docs/plan.md S5, S14). MSL, SPIR-V, HLSL and GLSL through Naga.
- `compile --target msl|spirv|hlsl|glsl`, each with the version it is written for; a feature a target lacks is an error naming both, never a quiet change.
- Each output checked by that platform's own tool where this machine has it (Metal's compiler on macOS, spirv-val, glslangValidator, dxc), and recorded as not checked where it has not.
- docs/platforms.md: a table of target against produced, compiled and run, with host and date. Only what was done is claimed.
- The harness on Vulkan as well as Metal where the machine offers it; Linux when reachable.
Done when the table is filled from runs, gaps included.
