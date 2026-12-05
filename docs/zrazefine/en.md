# ZRAZEFINE Rust Edition — Guide
[Русский](ru.md) · [Home](../../README.md)

## Installation
Requirements: arm64 iPhone or iPad, iOS/iPadOS 15 or later, free storage and a lawful Minecraft account where needed. Releases are unsigned IPA packages. Download Stable from GitHub Releases. Testers extract the Beta .7z with the password supplied separately by the maintainer. Choose an installation method compatible with your device and account. AltStore or SideStore can sign an IPA using your Apple account subject to their own compatibility and signing rules; follow their official documentation. If TrollStore is already installed on a supported device, use its IPA import option. Do not remove the old app before backing up your data. Follow the in-game setup to obtain the required game files; no Mojang game files are bundled in releases.

## Worlds and updates
In Files, locate the app's Documents folder under On My iPhone/iPad and copy it to a separate backup. Stable and Beta use the same bundle ID and normally replace one another if the installation identity is compatible; data preservation depends on the installation method. Updates are manual from Releases or the website. Restore backups only if necessary.

## Controls and settings
Use the existing touch interface and the game's Options to adjust touch sensitivity, buttons, graphics, audio and input. Exact options depend on the renderer and device. See [touch controls](../android-controls.md), [controllers](../controllers.md), [graphics](../graphics.md) and [performance](../perf-platform.md).

## Mods, resource packs and shaders
Import supported content via Files or the in-game catalog. Enable installed resource packs through the pack menu. On iOS native mods must be compiled into the app; arbitrary Java/Fabric mods and arbitrary downloaded native libraries are not interchangeable with Rust mods. Catalog builds depend on the mod-build service configuration. Back up worlds before testing a mod. Shaders depend on Metal and compatible shader packs; see [resource packs](../resource-packs.md), [mods](../mods.md), [native mods](../native-mods.md), [shaders](../shaders.md).

## Troubleshooting
If installation fails, verify iOS compatibility, signing method, storage, and that the archive extracted correctly. If launch fails, try the last known working release after backing up data. If content is missing, verify format and the pack is enabled. Report device, iOS version, ZRAZEFINE build, reproduction steps and relevant redacted logs via GitHub Issues. Do not include passwords, tokens or personal data.

## Building
Use macOS with Xcode, XcodeGen, Rust (version in tools/ci/rust-version), target aarch64-apple-ios and Python 3; use the workflow as the reference for dependencies and game-file preparation. Run the iOS workflow from main for a local-development artifact or use the official Beta workflow on dev. Set repository Actions secret BETA_PASSWORD (12 or more characters) before running Beta. Publish Stable only after device testing: run ZRAZEFINE · Stable on main with the tested Beta tag and changelog. GitHub Pages must be enabled with source GitHub Actions. See [build internals](../ios.md).
