# 启动器

[下载启动器 1.0.0](https://github.com/FPSMasterTeam/FPSMaster-Launcher/releases/tag/v1.0.0) · [查看源码](https://github.com/FPSMasterTeam/FPSMaster/tree/main/launcher)

**最终版无需 FPSMaster 账号。** 项目于 2026 年 12 月 31 日停止维护。旧版用户可按更新提示升级，也可直接下载上方安装包。旧账号仍可在[官网导出个人数据](https://fpsmaster.com/export/)。

## 支持的平台

| 平台 | 安装包 |
| --- | --- |
| Windows x64 | 安装程序 |
| Windows 7 x64 | 单独构建的安装程序 |
| Linux x64 | `.deb` 包 |
| macOS（Apple Silicon） | `.dmg` |

不提供 Intel Mac 安装包。Intel Mac 用户可以手动安装客户端，见[常见问题](/guide/faq#intel-mac-怎么办)。

## 下载与安装

1. 从本页顶部的发布页下载对应系统的安装包。Windows 7 请选文件名含 `Win7` 的版本。
2. 按平台安装：
   - Windows：运行安装程序，按提示完成。
   - Linux：在终端执行 `sudo dpkg -i 文件名.deb`，或用系统的软件安装器打开。
   - macOS：打开 `.dmg`，把应用拖进「应用程序」文件夹。
3. 启动它。

## 选择 Minecraft 游玩档案

- **正版账号**：微软验证。进大多数正版服务器需要它。登录时会打开浏览器完成微软授权。
- **离线账号**：输入一个用户名即可。只能进允许离线登录的服务器。

添加方法：点首页右上角的「游玩档案」卡片，展开后点「添加账号」，选离线或正版，按提示完成。切换和删除账号也在这个卡片里。如果还没有任何游玩档案就点了启动，会自动弹出创建窗口。

## 启动 FPSMaster 客户端

1. 玩 Forge 1.8.9 选 **Edge 2.0.0**。玩 Fabric 选 **Nova 1.0.0**，再选择对应的 Minecraft 版本。
2. 第一次启动请联网。启动器会下载运行环境、游戏资源、加载器和客户端。Nova 首次打开还需要下载内置浏览器组件。
3. 资源齐全后，可以用离线账号启动。若预设下载失败，请从 [Edge](https://github.com/FPSMasterTeam/FPSMaster/releases/tag/v2.0.0) 或 [Nova](https://github.com/FPSMasterTeam/FPSMaster-Nova/releases/tag/v1.0.0) 发布页下载对应的 JAR，在实例设置的模组页手动导入。Edge 普通 JAR 需要 Forge。

Extreme 是[实验原型](/about/experiments)，最终版不提供该预设。

## 创建自己的实例

除了预设，也可以建普通实例：

1. 进入安装页。
2. 选 Minecraft 版本。
3. 选加载器：原版、Forge 或 Fabric。
4. 需要 OptiFine 就勾上（可选项）。
5. 开始安装，等待完成。

每个实例的版本、模组和设置相互独立。在实例页可以改名、调整启动参数等设置。

## 内容库

侧边栏的「内容」页（内容库）用来给实例装内容，不用自己下文件再拖目录。

- 支持的类型：模组、资源包、光影、世界。
- 搜索来源：Modrinth 和 CurseForge。

用法：选中一个实例，打开内容页，选类型，搜索，点安装。内容会装进这个实例自己的目录，不影响其他实例。

## 下载来源与旧版兼容

已发布的启动器 1.0.0 从 GitHub 下载预设文件。自行编译当前[归档源码](https://github.com/FPSMasterTeam/FPSMaster/blob/main/launcher/catalog/README.md)时，预设 JAR 按摘要从 Modrinth 或 CurseForge 获取。请勿用旧 Beta 替代最终版。

更多平台限制和排查方法见[常见问题](/guide/faq)。
