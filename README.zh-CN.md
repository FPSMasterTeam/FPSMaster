<p align="center">
  <img src="clients/edge/pictures/logo.png" width="88" alt="FPSMaster">
</p>

# FPSMaster

[English](README.md) · **简体中文** · [Modrinth](https://modrinth.com/mod/fpsmaster)

FPSMaster 为 Minecraft Java 版提供自定义 HUD、游戏回放和渲染优化。Edge 面向 Forge 1.8.9，Nova 用一套 Kotlin 和 Java 源码支持六个 Fabric 版本。桌面启动器可以安装这两款客户端。

## 下载

| 产品 | 适用平台 | 最终版本 |
| --- | --- | --- |
| [启动器](launcher/) | Windows x64（含 Windows 7）、Linux x64、Apple 芯片 macOS | [1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Launcher/releases/tag/v1.0.0) |
| [Edge](clients/edge/) | Forge · 1.8.9 | [2.0.0](https://github.com/FPSMasterTeam/FPSMaster/releases/tag/v2.0.0) |
| [Nova](clients/nova/) | Fabric · 1.19.2、1.20.1、1.21.1、1.21.8、1.21.11、26.2 | [1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Nova/releases/tag/v1.0.0) |

项目于 2026 年 12 月 31 日停止维护。最终版无需 FPSMaster 账号，下载链接保留原发布地址。

<p>
  <img src="clients/edge/docs/prototypes/shots-impl/final-mainmenu.png" width="49%" alt="Edge 主菜单预览">
  <img src="clients/edge/docs/prototypes/shots-impl/final-clickgui.png" width="49%" alt="Edge 模块设置预览">
</p>

*Edge 1.0.2 测试版界面预览。*

## 源码导航

| 模块 | 内容 | 技术栈 |
| --- | --- | --- |
| [Edge](clients/edge/) | 1.8.9 客户端、HUD、回放与渲染 | Java、Forge、Mixin |
| [Nova](clients/nova/) | 六个游戏版本共用一套功能实现 | Kotlin、Java、Fabric、Stonecutter |
| [启动器](launcher/) | 加载器安装、实例管理和游戏启动 | Rust、Tauri、React、TypeScript |
| [Extreme](experiments/extreme/) | 原生渲染器和协议 47 实验 | Rust、wgpu、WGSL |
| [Prism](libs/prism/) | Edge 和 Nova 共用的 UI 组件 | Java 8 |
| [Cadence](libs/cadence/) | 音乐数据与逐字歌词 | Kotlin |
| [mcef-nova](libs/mcef-nova/) | 在 Nova 中嵌入 Chromium | Java、CEF |
| [文档站](docs/) | 玩家指南与开发文档 | VitePress |

Extreme 是研究原型，未达到可游玩状态，最终版启动器不提供该选项。

## 构建与许可

[构建步骤与代码来源](BUILDING.md) · [各模块许可证](LICENSES.md)

各模块有独立的构建工具和许可证。进入对应目录后再构建。从源码构建的 Edge 与 Nova 均内置 [Cadence 0.1.3](clients/vendor/maven/top/fpsmaster/music-api/0.1.3/)。已发布的 Edge 2.0.0 下载包未包含这次更新。
