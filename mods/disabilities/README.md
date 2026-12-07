# Disabilities for ZRAZEFINE

A Rust port of OddSense’s Disabilities 0.5.0+26.3 for the experimental ZRAZEFINE iOS WebAssembly client. The mod uses its own code and resources. These conditions are game rules.

## Install and play

Use the experimental IPA built from the same engine revision as the mod. This version uses the engine’s angular crosshair offset for targeting blocks and entities. Import `disabilities.hmod` through the game’s mod importer, enable it, and enter a world. The server and clients need the package for its synchronized gameplay and presentation.

The clock starts at ten minutes. When it expires, each online player receives one random condition they do not have. An empty server pauses the clock. The controller opens the touch menu. It includes a personal exclusion list, display language, HUD visibility and a switch for camera motion. On a keyboard, **5** toggles the list. Hover over a listed condition in the inventory to see its description.

## Operator commands

Both `/disability` and `/dis` require game-master permission (level 2). Player arguments accept player names and Minecraft selectors.

| Example | Result |
| --- | --- |
| `/dis give @s asthma` | Give one condition. Use `all` or `random` in place of its ID. |
| `/dis remove @s asthma` | Remove a condition, all conditions, or a random active condition. |
| `/dis next` | Grant another random condition to each online player. An optional selector limits the recipients. |
| `/dis list` | List your conditions. An optional selector lists those players’ conditions. |
| `/dis timer 0.05` | Restart the shared countdown at three seconds. Intervals range from 0.05 to 720 minutes. |
| `/dis timer off` | Pause automatic grants. |
| `/dis reset` | Clear the run for all players, including players who rejoin later, and restart the countdown at the configured interval. |

Existing player saves retain their conditions. The first player to join a pre-0.4 world supplies its initial shared timer. Personal HUD, language and motion preferences remain per-player.

## Compatibility

The port includes the 30 original IDs. Camera motion can be enabled in the controller. Forgotten inventory slots render empty and reveal on interaction. The game renders scrambled HUD and menu text while preserving chat input and settings. Deafness mutes every game sound category except voice. Remote limb rendering depends on tracked player state. Full-frame grayscale depends on the renderer’s target format. On-device visual and multiplayer equivalence requires gameplay testing.

The **Build Disabilities hmod** workflow tests the Rust crate, checks its WASM target, packages it and validates its checksum. Its downloadable artifact is a test build.

## Validation update
The integrated-world test now exercises the individual grant, duplicate grant, removal and duplicate removal commands for every one of the 30 IDs. The mod also clears pending random movement when input is blocked, clears leftover condition state on removal, and synchronizes task transitions without waiting for the next one-second update. Builds of the matching client and mod are requested on the parity branch. These checks are not a substitute for an on-device visual or complete behavior test; the artifact is a test build, not a certified exact port.
