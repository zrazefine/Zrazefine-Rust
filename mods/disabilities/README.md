# Disabilities — ZRAZEFINE 0.2.0 (source only)

Independent Rust adaptation of the gameplay rules in the provided Disabilities 0.5.0+26.3 JAR by OddSense (ARR). No original Java code, assets or bytecode redistributed. These are fictional game mechanics, not medical descriptions or simulations. Motion effects are opt-in, no flashing effects are included.

## Build status
Automatic push builds are disabled by request. No compilation or device test was run for this revision. The source targets the existing experimental WASM client, not main/dev. The earlier workflow was cancelled. Build manually only when the maintainer requests it.

## Controller
Six-row controller menu, individually toggle conditions, right-click to exclude an item from the random pool, pause/randomize timer, adjust interval, remove random/all, enable available, clear exclusions, choose RU/EN and toggle HUD/motion. State is intended to persist and synchronize via a typed attachment. A top-right HUD replaces the action-bar status. The controller cannot be intentionally scrambled by the inventory shuffle. Item operations restore the original stack on refusal where possible; full-inventory kleptomania allows a drop rather than deleting it.

## Coverage / parity audit
All 30 original identifiers are retained. The following 29 have source implementations, not verified compatibility or exact parity:
- blind: blindness and sprint restriction
- deaf: suppress positional and entity-bound world sounds; UI/music may still play
- diabetes: four original food damage tiers
- schizophrenia: occasional ambient sounds/particles; not the original client shadow renderer
- mute: chat cancellation, controller fallback still usable
- seizures: bounded game slowdown/episode from random and low-hunger triggers; no flashing; damage/effect triggers not yet exact
- cancer: progressive maximum health loss, floor of six base HP, restore own modifier on removal
- ocd: crouch, jump, mine stone and place dirt variants, progress and deadline; simplified selection and overdoing not yet exact
- amputated_offhand: swap cancellation, offhand evacuation, arm hiding; armor layers may remain
- amputated_leg: ground motion restriction and leg hiding; movement needs gameplay verification
- dyslexia: obfuscated chat; menu and all other text not yet covered
- short: scale/reach modifiers
- dementia: inventory shuffle; per-slot hidden-until-click visuals not yet covered
- asthma: sprint accumulation, recovery, damage and HUD; not exact vanilla air-bubble replacement
- cerebral_palsy: occasional movement drift; clicks not yet emulated
- narcolepsy: temporary movement lock and dark sleep overlay
- parkinsons: optional bounded view drift; not exact crosshair-only motion
- pollen_allergy: flower proximity poison, radius two; not exact pollen block list
- insomnia: refuse bed sleep
- arthritis: attack/mining speed modifiers
- brittle_bones: fall modifiers
- adhd: selected hotbar randomization
- tourettes: bounded optional camera drift, non-offensive local notification (not original word list)
- vertigo: optional tilt/spin and nausea episodes
- prosopagnosia: neutral common mob marker; not the original replacement model
- scoliosis: optional constant camera tilt
- kleptomania: return tossed stack, cancel toss only on successful restoration
- lactose_intolerance: milk bucket and pumpkin pie game rule; exact food list still needs verification
- anosognosia: hides list and HUD, controller remains accessible

## Remaining engine dependency
**color_blind:** original requires a grayscale post-process for the scene; the current WASM host exposes camera, fog and draw hooks but no general post-process setter. Do not implement as gray fog or pretend an overlay changes saturation. A proper renderer capability (or a supported shader pack integration) and likely a new IPA are needed for this last feature.

Remaining exact parity, API signatures and compatibility must be verified before release. A source change is not a successful build.
