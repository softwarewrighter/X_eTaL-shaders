# Triangle

The color of X_eTaL-graphics' triangle as X_eTaL functions, for the
interface `flat-v1`:

```bash
scripts/xs compile examples/triangle/Triangle.xtl --interface flat-v1 --fragment c_olor --out DIR
```

writes `color.wgsl`, `color.interface.json` and `color.map.json`.
`c_olor` gives the color between the corners, opaque; `g_ray` gives its
brightness.
