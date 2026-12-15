Saga 4 step 5: in-graphics (asks GR1, GR2, GR3). X_eTaL-graphics draws with artifacts made here.
- If GR1 is not at a commit that can be pinned, STOP: tell the user, reserve this step for X_eTaL-graphics, and go on to step 6.
- The artifacts of the triangle, the BRDF and the CRT (and the instanced motion if its interface landed) loaded by X_eTaL-graphics at the new pin, through its own command line, from work/graphics; nothing edited there.
- Its goldens judge: the generated triangle and BRDF against its committed pictures under its own tolerance.
- An X_eTaL program through the facade, if GR3 has landed: load a shader, set it on a mesh, turn a uniform.
- A wrong artifact (another interface, an old version) is refused by X_eTaL-graphics with a message: check, and file what is not.
Done when X_eTaL-graphics' own comparison passes with a compiled shader in place of its hand-written one.
