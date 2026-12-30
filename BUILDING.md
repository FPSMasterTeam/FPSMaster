# Building FPSMaster

Each directory is a standalone build. Run the commands below from the repository root in a POSIX shell. On Windows use Git Bash or the module's Gradle batch wrapper.

## Edge

Use JDK 21 for Gradle. Minecraft 1.8.9 itself runs on Java 8. See the [Edge setup guide](clients/edge/docs/development_environment.md) for the runtime.

Edge and Nova both bundle Cadence 0.1.3 from [the shared Maven directory](clients/vendor/maven/top/fpsmaster/music-api/0.1.3/). Gradle resolves this module exclusively from that directory. No Git history or local Maven installation is required. The published Edge 2.0.0 downloads still contain the older library.

```bash
(cd clients/edge && ./gradlew build packageAotDistribution)
```

The regular JAR and the AOT runtime both include Cadence. Edge resolves Prism from its own `vendor/maven` directory.

## Nova and shared libraries

Use JDK 21 for the 1.x versions and install JDK 25 for 26.2. The Nova build includes a Maven directory with Prism 0.3.0 and mcef-nova 1.0.3. Building the libraries is optional.

```bash
(cd clients/nova && ./gradlew :1.21.11:build)
(cd libs/prism && ./gradlew build)
(cd libs/cadence && ./gradlew build)
(cd libs/mcef-nova && ./gradlew build)
```

## Launcher, Extreme and documentation

Use Node.js 22.18+ with npm for the TypeScript tests, a Rust toolchain and [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for the desktop shell.

```bash
(cd launcher/tauri-app && npm ci && npm run typecheck && npm test && npm run build)
(cd launcher/tauri-app/src-tauri && cargo test --locked)
(cd experiments/extreme && cargo check --workspace --locked)
(cd docs && npm ci && npm run docs:build)
```

The [launcher guide](launcher/README.md) covers platform-specific installers. This build resolves the seven preset JARs through Modrinth and CurseForge. Follow the [publication checks](launcher/catalog/README.md) before packaging it. Preserve the GitHub URLs for older launchers, Edge AOT and installer updates.

## Source history

The import keeps the original commit IDs. The project directories were added after the commits below, so use paths relative to the original repository when inspecting those revisions.

| Directory | Original repository | Imported revision |
| --- | --- | --- |
| `clients/edge` | FPSMaster-Edge | `6ae43cad` |
| `clients/nova` | FPSMaster-Nova | `fc2e29fe` |
| `experiments/extreme` | FPSMaster-Extreme | `3851c067` |
| `launcher` | FPSMaster-Launcher | `2dd4a0bd` |
| `libs/prism` | fpsmaster-prism | `00c27a9c` |
| `libs/cadence` | Cadence | `e9e02347` |
| `libs/mcef-nova` | mcef-nova | `2c1a6f48` |
| `docs` | Docs | `9b15de50` |

The documentation site was imported from `main`. The other modules use `final/release`. For version-specific instructions, refer to each module’s README and changelog. Older guides may describe features that were retired before the final release.
