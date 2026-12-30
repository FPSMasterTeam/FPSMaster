<p align="center">
  <img src="clients/edge/pictures/logo.png" width="88" alt="FPSMaster">
</p>

# FPSMaster

**English** · [简体中文](README.zh-CN.md) · [Modrinth](https://modrinth.com/mod/fpsmaster)

FPSMaster brings a customizable HUD, replay tools and rendering options to Minecraft Java Edition. Edge targets Forge 1.8.9. Nova uses one Kotlin and Java codebase to support six Fabric versions. The desktop launcher installs either client.

## Downloads

| Edition | Platform | Final release |
| --- | --- | --- |
| [Launcher](launcher/) | Windows x64 including Windows 7, Linux x64, macOS on Apple silicon | [1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Launcher/releases/tag/v1.0.0) |
| [Edge](clients/edge/) | Forge · 1.8.9 | [2.0.0](https://github.com/FPSMasterTeam/FPSMaster/releases/tag/v2.0.0) |
| [Nova](clients/nova/) | Fabric · 1.19.2, 1.20.1, 1.21.1, 1.21.8, 1.21.11, 26.2 | [1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Nova/releases/tag/v1.0.0) |

Maintenance ends on December 31, 2026. The final clients work without an FPSMaster account. Download links point to the original release assets.

<p>
  <img src="clients/edge/docs/prototypes/shots-impl/final-mainmenu.png" width="49%" alt="Edge main menu preview">
  <img src="clients/edge/docs/prototypes/shots-impl/final-clickgui.png" width="49%" alt="Edge module settings preview">
</p>

*Edge interface previews from the 1.0.2 beta.*

## Inside the repository

| Module | What it does | Stack |
| --- | --- | --- |
| [Edge](clients/edge/) | HUD, replays and rendering for 1.8.9 | Java, Forge, Mixin |
| [Nova](clients/nova/) | Shares features across six game versions | Kotlin, Java, Fabric, Stonecutter |
| [Launcher](launcher/) | Installs loaders, manages instances and starts the game | Rust, Tauri, React, TypeScript |
| [Extreme](experiments/extreme/) | Explores a native renderer and a protocol 47 implementation | Rust, wgpu, WGSL |
| [Prism](libs/prism/) | Shares UI components between Edge and Nova | Java 8 |
| [Cadence](libs/cadence/) | Fetches music metadata and synchronized lyrics | Kotlin |
| [mcef-nova](libs/mcef-nova/) | Embeds Chromium in Nova | Java, CEF |
| [Documentation](docs/) | Player and developer guides in Chinese | VitePress |

Extreme is a research prototype. It never reached a playable release and is excluded from the final launcher.

## Building and licensing

[Build instructions and source history](BUILDING.md) · [Module licenses](LICENSES.md)

Each module keeps its own build tools and license. Start in the module directory. Source builds of Edge and Nova bundle the same [Cadence 0.1.3](clients/vendor/maven/top/fpsmaster/music-api/0.1.3/). The published Edge 2.0.0 downloads predate this change.
