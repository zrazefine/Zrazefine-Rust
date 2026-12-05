<p align="center"><img src="docs/zrazefine-mark.svg" width="104" alt="ZRAZEFINE"></p>
<h1 align="center">ZRAZEFINE</h1>
<p align="center"><b>English</b> · <a href="README.ru.md">Русский</a></p>
<p align="center">Minecraft on iPhone &amp; iPad. Native Rust client.</p>
<p align="center">
  <img alt="iOS 15+" src="https://img.shields.io/badge/iOS%20%2F%20iPadOS-15%2B-111111?style=flat-square">
  <img alt="Java Edition 26.3" src="https://img.shields.io/badge/Java%20Edition-26.3-111111?style=flat-square">
  <img alt="MIT" src="https://img.shields.io/badge/License-MIT-111111?style=flat-square">
</p>
<p align="center">
  <a href="https://github.com/zrazefine/Zrazefine-ios/actions/workflows/ios.yml"><strong>Download builds</strong></a> ·
  <a href="https://t.me/onetoller">Telegram</a> ·
  <a href="https://youtube.com/@onezraze">YouTube</a>
</p>

---

## Overview

ZRAZEFINE is an independent mobile client project focused on iOS 15 compatibility, native performance and a clean monochrome interface.

- Minecraft: Java Edition 26.3, implemented in Rust.
- Touch controls, controller and keyboard support.
- Customizable Control Hub and a redesigned startup experience.
- Single-player worlds, multiplayer and supported resource packs.

## Download and installation

[Releases](https://github.com/zrazefine/Zrazefine-ios/releases) · [Project website](https://zrazefine.github.io/Zrazefine-ios/)

The independent client starts at version **1.0.0** with bundle identifier `com.zrazefine.minecraft`. Back up worlds and settings before moving from the old identifier; iOS treats it as a different app. The latest published IPA is named `ZRAZEFINE-iOS.ipa`.

1. Open [iOS builds](https://github.com/zrazefine/Zrazefine-ios/actions/workflows/ios.yml).
2. Select a successful iOS workflow run and download its unsigned IPA artifact.
3. Extract the artifact ZIP and install the IPA with a compatible sideloading method.
4. Launch the app and complete first-run setup.

The minimum deployment target is iOS/iPadOS 15.0. A previous build was reported working on iPad 9 with iPadOS 15.5; the redesigned build and other devices still require testing. An unsigned IPA must be installed with a compatible signing or sideloading tool.

## Development

The iOS workflow builds the client and retains the unsigned IPA. Technical implementation notes are in [docs/ios.md](docs/ios.md). Report reproducible problems in [Issues](https://github.com/zrazefine/Zrazefine-ios/issues).

## License and credits

ZRAZEFINE is maintained by **ZRAZEFINE**. It is an independent adaptation of the MIT-licensed [Horizon Pocket Edition](https://github.com/shopifygav222/horizon-pocket-edition-ios), [Starling](https://github.com/starling-client/starling) and [Horizon](https://github.com/ludovic111/horizon). Original authors retain their copyright; see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Not an official Minecraft product. Not affiliated with Mojang or Microsoft. Game files are obtained separately; online play requires an appropriate account and game entitlement.
