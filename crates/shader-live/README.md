# shader-live

Builds the live page: the functions of `examples/live/Live.xtl`,
compiled by this repository's crates, written into `web/index.html`
with the WGSL entry points that call them. `just pages` runs it, `just
serve` shows the result at http://localhost:8137/, `just publish` puts
it on GitHub Pages.

To add a shader, write a function of a place and a time in
`Live.xtl`, giving red, green and blue, and list it in `DEMOS`
(`src/lib.rs`).
