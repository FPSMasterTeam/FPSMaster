# Changelog

## 0.3.0（最终版，停止维护日期：`<停止维护日期>`）

相对 0.2.2：

- 删除 `SharedSignIn`、`SignInBridge` 与 `MenuBridge` 的 FPSMaster 账号入口。
- 删除商城购买、余额、登录与远程同步状态 API 和购买弹窗；饰品均可直接装备。
- `CosmeticsBridge.Item` 删除 price/owned 参数及访问器，保留 equipped/builtin 和缩放策略。
- 增加 `cosmetics.empty`、`cosmetics.builtin` 文案，删除仅供商城/登录使用的测试。
- 补充离线迁移、vendor 分发、归档、架构、fork 与已知问题文档。
- 保持 Java 8 字节码；以 JDK 21 构建验证。不发布新 tag 或远端 Maven 产物。
