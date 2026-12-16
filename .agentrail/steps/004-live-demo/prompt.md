Live demo (asked for by the user on 2026-12-16, ahead of Saga 5's studio): a small public page of shaders this compiler wrote, drawn in the browser through WebGPU.
- examples/: a few X_eTaL color functions of a place and a time, compiled by shader-lower, shader-profile and shader-wgsl; the entry points and uniforms are written by hand until step interface. The page shows each picture moving, its X_eTaL and the WGSL it became. Nothing on the page claims more than that: precompiled, not edited live.
- The generator is Rust; the only script is the page's own, in web/index.html, as X_eTaL-graphics has it. A browser without WebGPU gets the picture and a sentence.
- The footer is X_eTaL-graphics' live page's: copyright, MIT License, Repository, X_eTaL live, X_eTaL extensions demos, and Build (host, commit, time).
- scripts/build-pages.sh, serve-pages.sh and publish-pages.sh (the gh-pages branch, one commit, as X_eTaL-gpu's); recipes pages, serve, publish. Publishing and turning Pages on need the user's yes the first time.
- README: the introduction, a screenshot that links to the live demo, the link, build instructions, copyright and license.
- The gate compiles the examples and validates them with Naga; the page is looked at in a browser before it is published.
Done when the page draws every example in a browser here, and, after the user's yes, at https://softwarewrighter.github.io/X_eTaL-shaders/.
