# shader-module

A whole WGSL module: the structures and entry points an interface asks
for, around a function compiled from X_eTaL, and its two descriptions,
`NAME.interface.json` and `NAME.map.json` (`interfaces/README.md`). Its
test compares the module made for `flat-v1` with X_eTaL-graphics'
`triangle.wgsl` through Naga's reflection of both.
