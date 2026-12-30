# 架构

Prism 是纯 Java 8 immediate-mode UI 库，不依赖 Minecraft、LWJGL 或加载器。

## 数据流

宿主收集输入到 `FrameInput`，创建 `UiFrame(host, theme)`，调用 `screen/Shared*`。
屏幕通过 `widget/Chrome` 等组件绘制到 `Canvas`，通过 `Input` 消费命中事件。
`*Bridge` 提供业务数据与操作，宿主负责导航、网络、持久化及游戏线程调度。

- `canvas/`、`host/`：字体、图片、画布和宿主接口。
- `input/`、`geom/`：输入、编辑键及命中测试。
- `theme/`、`widget/`：样式、布局辅助和基础交互组件。
- `screen/`：跨客户端共享屏幕和 bridge；实例可持有交互状态。
- `src/test/`：无头宿主、输入回归与 Java2D 对照。

## 扩展与边界

新后端实现 `UiHost/Canvas`，新屏幕新增 `SharedXxx` 与 `XxxBridge`。
需要点击的变换使用 `UiFrame` 变换栈，不能只变换底层画布。
字体/图片资源生命周期由宿主管理，重载后清理文字测量缓存。
UI 库不负责音乐协议、配置 schema、账户认证或游戏渲染。
