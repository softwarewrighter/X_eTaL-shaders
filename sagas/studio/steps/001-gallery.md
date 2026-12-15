Saga 5 step 1: gallery. A crate, shader-studio: a Yew page that draws the examples' precompiled artifacts through WebGPU.
- The artifacts are built into the page; pipelines are made from interface.json alone, and the sliders and color pickers from its uniforms, their ranges and defaults.
- One example at a time, chosen by name and by the address (`#crt`). Pause, time, size.
- A browser without WebGPU gets the example's picture and a sentence saying what is missing.
- Usable by keyboard, on a narrow screen, in light and dark.
- `just pages` builds it, `just serve` serves it. A headless browser check, as X_eTaL-graphics' check-pages does: each example draws with no console error.
Done when every example draws in a browser here and the check is a recipe.
