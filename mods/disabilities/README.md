# Disabilities — ZRAZEFINE 0.3.1 (source; runtime testing pending)

Independent Rust adaptation of the gameplay rules in the provided Disabilities 0.5.0+26.3 JAR by OddSense (ARR). No original Java code, assets or bytecode redistributed. These are fictional game mechanics, not medical descriptions or simulations. Motion effects are opt-in, no flashing effects are included.

## Build status
The build workflow is manual-only while parity work is in progress. Artifact upload remains disabled unless the parity verification gate is explicitly enabled. Earlier versions compiled and loaded on-device, but this revision and its renderer changes have not been compiled or tested on iOS.

## Controller
Six-row controller menu, individually toggle conditions, right-click to exclude an item from the random pool, pause/randomize timer, adjust interval, remove random/all, enable available, clear exclusions, choose RU/EN and toggle HUD/motion. State is intended to persist and synchronize via a typed attachment. The HUD now follows the Java reference's top-left, transparent colored list and separate bottom-centered OCD line. The controller cannot be intentionally scrambled by the inventory shuffle. Item operations restore the original stack on refusal where possible; full-inventory kleptomania allows a drop rather than deleting it.

## Coverage / parity audit
All 30 original identifiers are retained and have source implementations, not verified compatibility or exact parity. The historical notes below describe the earlier baseline; see the latest audit at the end.
- blind: blindness and sprint restriction
- deaf: suppress positional and entity-bound world sounds; UI/music may still play
- diabetes: four original food damage tiers
- schizophrenia: client-only depth-tested humanoid shadow, disappears when looked at or after 160 ticks; runtime verification pending
- mute: chat cancellation, controller fallback still usable
- seizures: bounded game slowdown/episode from random and low-hunger triggers; no flashing; damage/effect triggers not yet exact
- cancer: progressive maximum health loss, floor of six base HP, restore own modifier on removal
- ocd: crouch, jump, mine stone and place dirt variants, progress and deadline; simplified selection and overdoing not yet exact
- amputated_offhand: swap cancellation, offhand evacuation, arm hiding; armor layers may remain
- amputated_leg: ground motion restriction and leg hiding; movement needs gameplay verification
- dyslexia: obfuscated chat; menu and all other text not yet covered
- short: scale/reach modifiers
- dementia: inventory shuffle; per-slot hidden-until-click visuals not yet covered
- asthma: 10-second drain/recovery and vanilla air supply, with underwater handoff; UI parity pending
- cerebral_palsy: occasional movement drift; clicks not yet emulated
- narcolepsy: temporary movement lock and dark sleep overlay
- parkinsons: drifted crosshair sprite instead of camera rotation; attack indicator/raycast parity pending
- pollen_allergy: direct 5x5x5 flower tag scan, poison; bee proximity still pending
- insomnia: refuse bed sleep
- arthritis: attack/mining speed modifiers
- brittle_bones: fall modifiers
- adhd: selected hotbar randomization
- tourettes: bounded optional camera drift, non-offensive local notification (not original word list)
- vertigo: optional tilt/spin and nausea episodes
- prosopagnosia: independently textured humanoid replacement model; animation and special mobs still need parity tests
- scoliosis: optional constant camera tilt
- kleptomania: return tossed stack, cancel toss only on successful restoration
- lactose_intolerance: milk bucket and pumpkin pie game rule; exact food list still needs verification
- anosognosia: hides list and HUD, controller remains accessible

## Remaining engine dependency
**color_blind:** original requires a grayscale post-process for the scene; the current WASM host exposes camera, fog and draw hooks but no general post-process setter. Do not implement as gray fog or pretend an overlay changes saturation. A proper renderer capability (or a supported shader pack integration) and likely a new IPA are needed for this last feature.

Remaining exact parity, API signatures and compatibility must be verified before release. A source change is not a successful build.

## 0.2.1 changes
Timer advances regardless of creative/spectator game mode, commits independently of subsequent effects, integrated client prefers newer live state over stale attachment copies. Direct transient attribute writes replace command-driven modifiers; retry every five seconds. The Java HUD geometry, names and palette were audited from the supplied JAR. Hover descriptions, full grayscale, crosshair-only drift, inventory hiding/reveal and exact visual/audio parity are still outstanding. Strong motion effects remain opt-in; no flashing. The countdown regression test is present in source but has not been executed in this session.

## 0.3.0 assets and client effects
New original pixel art: 64px mod icon, 16px controller, 15px crosshair, black shadow texture, six humanoid texture tiles and two standalone models. No original copyrighted PNG or Java code is committed. Original shadow asset is uniform black; the Rust model uses an independently generated solid black texture. Shadow geometry uses a client-only instance, sampled floor collision, a 1/180 chance each active tick, a 160-tick lifetime and gaze-based removal. No real mob spawns. The crosshair uses a custom GUI sprite and does not rotate the camera for the tremor condition. Added manually selected companion shader (`disabilities-grayscale.hshader`, Options > Video Settings > Shaders > Shader Packs); this performs real luminance conversion of the world frame, not gray fog, but is not yet linked to the condition switch and does not recolor the HUD. Automatic grayscale on/off requires engine or shader-parameter integration; the grayscale menu condition remains disabled rather than misrepresenting support. Remaining issues: dementia hiding/reveal, exact text obfuscation, complete sound routing, full limb layers, exact animation/attack indicator, complete OCD pool. Build and device compatibility remain unverified. Previous 0.2.1 compile failure (Identifier conversion) corrected.

## 0.3.1 automatic grayscale and forgotten slots
All 30 condition entries now have source-side mechanics. Confirmed the pinned Rust source contains the vanilla `posteffect add <targets> <id>` / `remove` command and a post-chain renderer, so the mod now applies/removes its namespaced grayscale chain on acquisition, toggle, join and respawn. Other effects are not cleared. The companion shader is optional, not needed if the in-mod chain works. Dementia swaps different stacks or moves to an empty slot; hides both affected occupied slots until selection, click, or item change, preserving item contents. Client screen rendering uses exact menu slot boxes for player inventory and generic containers; HUD uses vanilla empty-slot texture and derives mobile hotbar zoom from the adjusted viewport. The presentation remains an overlay, not a render-time ItemStack replacement; unusual container types, controller magnifier, keyboard clicks and exotic layouts need tests. The new source is not equivalent to a tested full Java port. No flashing. No copyrighted source files are redistributed.

## Current Java 0.5.0 reference audit (unbuilt)
The original user-provided JAR was inspected locally. This implementation uses independent Rust logic and existing Minecraft resources, without redistributing the Java code or its assets.

- Server processing now runs per game tick. State snapshots synchronize every second and on new conditions. OCD tasks select available inventory blocks or nearby mineable blocks, track actual progress, enforce a deadline and a completion grace period. Asthma, pollen and bee proximity, hunger/damage triggers, random inventory swaps and cake/milk consumption are closer to the reference.
- Client effects have separate timers for sleep, random input, phantom sounds and tremor. The replacement mob renderer first tries the built-in Steve model and texture with animated limbs; independent fallback models remain for compatibility. Offhand selection respects handedness and the hidden leg is the right one.
- The branch now also modifies the Horizon renderer: the grayscale chain is moved to after HUD composition for SDR copyable targets. This needs a new compatible client/IPA; HDR and non-copyable targets retain the early scene-only path.
- Remaining verification: build/type-check the changed WASM and renderer, confirm the live engine API and model/texture identifiers, check the displaced crosshair against hit targeting and attack indicator, check hidden slots on each supported menu and equipment layers, validate all 30 conditions in isolation and in combinations on iOS. The original slash-command interface and exact HUD tooltips are not yet fully reproduced. Motion remains opt-in, no flashing, and original offensive random chat wording is not reproduced.
- Nine pure-logic tests are included, but they have not been executed for this revision. A source change is not evidence that the game behavior is working.
