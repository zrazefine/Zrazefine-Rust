# Disabilities — ZRAZEFINE (experimental source port)

Independent Rust implementation based on the gameplay behavior of Disabilities 0.5.0+26.3 (OddSense); no original assets or bytecode redistributed. These are fictional gameplay rules, not medical descriptions. The original JAR is ARR. This initial port is **not feature-complete** and has not been tested on iOS.

## Install after CI succeeds
Use the experimental IPA from run 47662103995. Copy disabilities.hmod into horizon-mods beside options.txt, enable in Options > Mods or add mod.disabilities:true to horizon-mods.txt, then restart. The controller is given on joining when possible; it is also in the creative tab. Use it to open the six-row settings menu. Chat fallback: .dis, .dis help, .dis list, .dis random, .dis clear, .dis toggle <id>. Random challenge timer defaults to 10 minutes; motion effects are opt-in. Pending mechanics cannot be selected. The state is session-only for this version; remove limitations before disabling the mod.

## Coverage
- blind — implemented in source / needs gameplay verification
- color_blind — not yet implemented
- deaf — not yet implemented
- diabetes — approximate / needs gameplay verification
- schizophrenia — approximate / needs gameplay verification
- mute — implemented in source / needs gameplay verification
- seizures — approximate / needs gameplay verification
- cancer — implemented in source / needs gameplay verification
- ocd — approximate / needs gameplay verification
- amputated_offhand — not yet implemented
- amputated_leg — approximate / needs gameplay verification
- dyslexia — not yet implemented
- short — implemented in source / needs gameplay verification
- dementia — not yet implemented
- asthma — approximate / needs gameplay verification
- cerebral_palsy — approximate / needs gameplay verification
- narcolepsy — approximate / needs gameplay verification
- parkinsons — approximate / needs gameplay verification
- pollen_allergy — approximate / needs gameplay verification
- insomnia — not yet implemented
- arthritis — implemented in source / needs gameplay verification
- brittle_bones — implemented in source / needs gameplay verification
- adhd — implemented in source / needs gameplay verification
- tourettes — approximate / needs gameplay verification
- vertigo — approximate / needs gameplay verification
- prosopagnosia — not yet implemented
- scoliosis — not yet implemented
- kleptomania — not yet implemented
- lactose_intolerance — approximate / needs gameplay verification
- anosognosia — implemented in source / needs gameplay verification

Limitations: no dedicated upper-right custom HUD, no persistent state, no full client mixin rendering/audio replacement, no exact OCD task pool, no full sugar table, no exact inventory or limb model effects. The item GUI uses a vanilla chest-style menu, not a bespoke screen. No flashing. Mod is built separately from IPA.
