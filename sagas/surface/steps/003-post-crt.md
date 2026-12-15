Saga 4 step 3: post-crt (docs/plan.md S10). post-v1, and a historical display.
- post-v1: a full-screen pass. A pixel's own color is not enough for curvature or bloom, which read other places of the picture: that is texture sampling (ask GP4). If GP4 has landed use it; otherwise decide with the user between a fixed number of sampling positions computed by one X_eTaL function and their colors combined by a second, and moving the curvature to Saga 6.
- examples/crt/: scanlines, shadow mask, phosphor tint, vignette, and curvature if decided; each a small X_eTaL function, combined; their strengths are uniforms.
- A picture of text to run it on, made here.
- Presets for two or three displays, their sources named where a figure is claimed.
Done when the CRT example draws in the harness and its parts each have a test.
