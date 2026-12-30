# Building FPSMaster

Use a full Git clone for access to the original source history. Each directory is a standalone build. Run the commands below from the repository root in a POSIX shell. On Windows use Git Bash or the module's Gradle batch wrapper.

## Edge

Use JDK 21 for Gradle. Minecraft 1.8.9 itself runs on Java 8. See the [Edge setup guide](clients/edge/docs/development_environment.md) for the runtime.

Edge 2.0.0 uses Prism from its own `vendor/maven` and resolves Cadence 0.1.2 through Maven Local. The source in `libs/cadence` is newer. To keep the original dependency version, extract the 0.1.2 source from the imported history and use a repository-local Maven directory.

```bash
set -e
work="$PWD/.local-build"
mkdir -p "$work/cadence-0.1.2"
git archive -o "$work/cadence.tar" a35ba86e6f942672d852c0ea2d0ff4abaf0c8a2c
tar -xf "$work/cadence.tar" -C "$work/cadence-0.1.2"
(cd "$work/cadence-0.1.2" && ./gradlew -Dmaven.repo.local="$work/maven" publishToMavenLocal)
(cd clients/edge && ./gradlew -Dmaven.repo.local="$work/maven" build)
```

For subsequent builds only the last command is needed with the same `work` path.

## Nova and shared libraries

Use JDK 21 for the 1.x versions and install JDK 25 for 26.2. The Nova build includes a Maven directory with Prism 0.3.0, Cadence 0.1.3 and mcef-nova 1.0.3. Building the libraries is optional.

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

The [launcher guide](launcher/README.md) covers platform-specific installers. The [catalog](launcher/catalog/catalog.json) references the original GitHub release assets. Existing launchers also read updates from the original Launcher repository. Preserve those URLs when maintaining a mirror.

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
