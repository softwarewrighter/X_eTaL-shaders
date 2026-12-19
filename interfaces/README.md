# Interfaces

An interface says what a pipeline gives a shader's stages and what it
expects back. A function compiled with `xetal-shader compile
--interface NAME --fragment F` becomes a whole WGSL module whose entry
points are the interface's; the function itself never sees structures
or attributes. Each interface is versioned: a change that a pipeline
would notice is a new name (`flat-v2`), never an edit.

| Interface | For |
| --------- | --- |
| [`flat-v1`](flat-v1.xtln) | unlit triangles with a color at each corner, as X_eTaL-graphics draws its triangle |

## The file

An interface is a `.xtln` file (X_eTaL's data notation), read by
X_eTaL's own reader. `xetal data interfaces/flat-v1.xtln` shows its
values. Its entries:

| Entry | Holds |
| ----- | ----- |
| `name`, `version` | the interface's name and version |
| `entries` | an object: the names of the `vertex` and `fragment` entry points |
| `vertexIn` | a table (columns `name`, `location`, `type`): the vertex buffer's attributes |
| `position` | the vertex input that is the position in clip space; a vec2 gets depth 0 and w 1, a vec3 gets w 1 |
| `varying` | a table: what the vertex stage gives the fragment stage, in order; these are the fragment function's parameters |
| `fragmentOut` | an object: the color target's `location` and `type`, which the fragment function must give |

A type is `f32` or `i32`, or `vec2` to `vec4` of them. An `i32` between
the stages is not interpolated (`@interpolate(flat)`). Each name and
location is used once in a table, and each value between the stages is
a vertex input of the same name and type: the default vertex stage
copies it.

A table with one row writes its columns as vectors of one item, which
is how `.xtln` writes those: `1 r_eshape e_nclose "color"` for one text,
`1 r_eshape 0` for one number.

## NAME.interface.json

What a renderer needs to make a pipeline for the module, without
reading the WGSL. `schema` is `xetal-shader-interface/1`; a change
that a reader would notice is a new number.

| Key | Holds |
| --- | ----- |
| `interface` | `name` and `version` of the interface |
| `source` | the X_eTaL `file`, as it was given, and the `function` |
| `entryPoints` | for each stage: `stage`, `name`, `inputs` and `outputs`, each with `name`, `location` or `builtin`, and `type` |
| `vertexBuffers` | `arrayStride` in bytes, `stepMode`, and `attributes`, each with `location`, `format` (as WebGPU names it: `float32x3`) and `offset` |
| `bindings`, `features` | empty for flat-v1: no uniforms, textures or optional GPU features |

## NAME.map.json

Which X_eTaL each line of the WGSL came from. `schema` is
`xetal-shader-map/1`; `wgsl` is the module's file name; `ranges` is a
list of `lines` (the first and last, counted from 1) and `from`: the
`interface`, for the entry points, or the `file` and `function`. Until
X_eTaL-gpu's lowering records source lines (ask GP6 in
`docs/xetal-gpu-asks.md`), the function's lines map to the function as
a whole.

Both JSON files have their keys sorted, so the same input and pins
give the same bytes.
