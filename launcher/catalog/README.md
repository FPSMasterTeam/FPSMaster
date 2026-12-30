# 启动器发布清单

## 手动发布顺序

1. 准备 Edge 2.0.0 的 Forge JAR 和 Nova 1.0.0 的 6 个 Fabric JAR。Nova 对应 1.19.2、1.20.1、1.21.1、1.21.8、1.21.11 和 26.2。当前清单锁定 GitHub 最终版的原始文件。重新编译或修改包后，用实际上传文件重新生成清单再构建启动器。
2. 在 [Modrinth](https://modrinth.com/mod/fpsmaster) 项目 `EYsVyax4` 和 [CurseForge](https://www.curseforge.com/minecraft/mc-mods/fpsmaster) 项目 `1081006` 上传字节相同的 JAR。两边均选 **Release**，标好对应 Minecraft 版本和加载器，允许启动器下载。等待文件公开可用。
3. 在 `launcher/` 运行下列检查。第一条验证内置清单，第二条使用真实平台接口，分别下载两边的文件到临时目录并核对长度和 SHA-256。两条命令均不发布文件。第二条可从环境变量 `CURSEFORGE_API_KEY` 读取自己的密钥，未配置时使用启动器现有设置。

```sh
cd tauri-app/src-tauri
cargo test --locked platform_mods
cargo test --locked platform_mods::tests::verify_published_clients -- --ignored --exact --nocapture
```

4. 确认 14 项均输出 `verified` 后再打包启动器。若出现 404、项目或标签不匹配、无授权下载地址、文件摘要不一致，先核对平台发布状态和本地文件。不要仅按版本号选择文件。Nova 旧 Beta 的版本数字可能高于最终版。

## 运行方式

- 预设列表和文件摘要编译进启动器，读取列表不联网。已就绪的实例和手动导入的本地包沿用原流程。
- 需要下载时，先用 `platformSha1` 查询 Modrinth，失败后按项目、游戏版本、加载器和同一摘要查询 CurseForge。只使用平台返回的正式文件地址。任一平台的文件通过长度和 `checksum`（SHA-256）校验即可安装。两个来源都失败时报告错误，不自动改装 Beta 或其他 JAR。
- GitHub 的 `downloadUrl` 留给旧启动器和官网。新版预设 JAR 不从该地址下载。Edge 免 Forge 的 AOT ZIP 和四种启动器安装文件仍用原有 HTTPS 地址。
- 仅启动器自更新继续从内置、缓存、GitHub raw / jsDelivr 目录中选取有效且 `revision` 最大的一份。更新远程清单不会改变新版启动器内置的 JAR 摘要。

## 更新内置清单

只要沿用目前 7 个发行文件，就无需修改清单，也无需提前知道平台生成的文件 ID。若更换任何一个 JAR，请用真实产物生成清单。以下命令从包含全部 7 个 JAR 的目录读入现有文件名，保留 AOT 和启动器条目以及旧版所需的 URL，输出到独立文件供核对。请在 `launcher/` 执行。

```sh
python3 catalog/build_catalog.py --revision 4 --mods-directory /path/to/release --out catalog/next.json
```

检查文件大小和摘要后，用结果替换本地 `catalog/catalog.json`，重新运行上面的检查再构建。若更换版本号、文件名、旧版地址或推荐版本，请使用 `python3 catalog/build_catalog.py --help` 中的显式参数重新生成完整清单。每次发布远程目录都应递增 `revision`，确认链接实际内容和摘要一致，保留旧启动器依赖的原文件。脚本只生成本地文件。
