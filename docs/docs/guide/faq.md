# 常见问题

## Edge 和 Nova 怎么选

按你玩的 Minecraft 版本选：

- 1.8.9 用 [Edge](/guide/edge)，基于 Forge。
- 1.19.2、1.20.1、1.21.1、1.21.8、1.21.11、26.2 用 [Nova](/guide/nova)，基于 Fabric。

两个客户端相互独立，可以都装，互不影响。

## 从哪里下载

- [启动器 1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Launcher/releases/tag/v1.0.0)
- [Edge 2.0.0](https://github.com/FPSMasterTeam/FPSMaster/releases/tag/v2.0.0)
- [Nova 1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Nova/releases/tag/v1.0.0)

## 需要 FPSMaster 账号吗

最终版无需注册或登录 FPSMaster。安装时可选择本地离线账号或微软正版账号。需要正版验证的服务器仍需微软登录。旧用户可[登录并导出个人数据](https://fpsmaster.com/export/)，请妥善保存下载的 JSON 文件。

## 用启动器和手动装模组有什么区别

结果一样，过程不同。

启动器自动下载游戏本体、装加载器和客户端，管理账号和多个实例，点一下就能玩。适合不想折腾文件的玩家。

手动安装是自己装 Forge 或 Fabric，再把客户端 jar 放进 `mods` 文件夹。适合已经在用其他启动器、或想把客户端加进现有模组配置的玩家。

## 需要装 Fabric API 或其他前置吗

不需要。Nova 只依赖 Fabric Loader。Edge 只依赖 Forge 1.8.9。

## 为什么有些测试版的版本号更高

历史版本保留原来的编号。例如 Nova 1.0.3-beta.2 早于最终版 1.0.0。请在 [Modrinth](https://modrinth.com/mod/fpsmaster/versions) 或 [CurseForge](https://www.curseforge.com/minecraft/mc-mods/fpsmaster/files) 选择 Release，并检查游戏版本、加载器和文件名。

## Edge 和 Nova 的许可证为什么不一样

Edge 采用 GPL-3.0，Nova 和启动器采用 MIT，这是各仓库自己的选择。正常游玩没有区别。如果你要基于源码做二次开发或分发，先确认对应仓库的条款，细节见[许可证](/about/licenses)。

## Linux 能用吗

分两块看：

- 启动器提供 Linux x64 的 `.deb` 包，可以正常安装使用。
- Nova 在 Linux 上未经测试，能不能正常运行不保证。
- Edge 是普通的 Forge 1.8.9 模组，跟随原版 1.8.9 在 Linux 上的表现。

## Intel 核显能用 Nova 吗

Intel 核显未完成真机验证，可能无法显示 Web UI。建议先保留原实例与配置，另建实例测试。

## Intel Mac 怎么办

启动器不提供 Intel Mac 安装包。可以用其他启动器手动安装：装好 Forge 或 Fabric，把客户端 jar 放进 `mods` 文件夹即可，步骤见 [Edge](/guide/edge#手动安装) 和 [Nova](/guide/nova#手动安装)。

## 用客户端会被服务器封号吗

不能给出保证。每个服务器对第三方客户端的态度不同，反作弊的判定规则也不公开。上某个服务器之前，先看它的规则，拿不准就问服务器管理。

## 游戏出问题了怎么办

项目已归档，不再受理新的 Issue。先核对游戏版本、加载器和 Java 版本，再用独立实例排除模组冲突。已知问题见 [启动器](https://github.com/FPSMasterTeam/FPSMaster/blob/main/launcher/KNOWN_ISSUES.md)、[Edge](https://github.com/FPSMasterTeam/FPSMaster/blob/main/clients/edge/KNOWN_ISSUES.md) 和 [Nova](https://github.com/FPSMasterTeam/FPSMaster/blob/main/clients/nova/KNOWN_ISSUES.md)。
