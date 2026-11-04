# Prism

> 归档声明：本项目于 `<停止维护日期>` 停止维护，最终库版本 **0.3.0**。不再承诺修复或更新。
> 推荐从最终宿主的 `vendor/maven/top/fpsmaster/prism/0.3.0/` 获取 jar、sources jar、POM，
> 或从本仓库 `final/release` 构建。JitPack 坐标为
> `com.github.FPSMasterTeam:fpsmaster-prism:<tag-or-commit>`，需要使用实际存在的引用；
> 本轮未发布 tag，不能假设 `0.3.0` 已在 JitPack 可用。

> Minecraft-free immediate-mode GUI scaffold for the FPSMaster family.

Prism 是 FPSMaster 自研的轻量 immediate-mode UI 脚手架 —— 零 Minecraft / LWJGL / Fabric / Forge 依赖，以 `UiHost + Canvas` 抽象同时支撑 **跨版本** 与 **跨加载器**。

它被 `FPSMaster Edge (1.8.9)` 与 `FPSMaster Nova (1.19.2–1.21.11, Stonecutter)` 共用：同一套 `Shared*` 屏幕与 `Chrome` 组件，在两个客户端各自实现 `UiHost` 即可渲染。

## 构建、运行与目录

使用 **JDK 21** 运行 Gradle，输出 Java 8 字节码：

```bash
./gradlew --no-daemon --max-workers=2 build test publishToMavenLocal
./gradlew --offline --no-daemon --max-workers=2 build test
```

`--offline` 需要 Gradle wrapper 与测试依赖已缓存，不支持干净机器零缓存离线构建。
这是库，没有独立游戏入口；宿主实现 `UiHost/Canvas` 后驱动屏幕，单测可无游戏运行。

- `src/main/java/top/fpsmaster/prism/`：画布、输入、组件与共享屏幕。
- `src/test/`：无头交互与 Java2D 绘制测试。
- `docs/`：架构、fork 指南与图标资料；`prototypes/`、`tools/`：原型及开发工具。
- `build/libs/`：构建产物（非源码）。

详见 [架构](docs/ARCHITECTURE.md)、[Fork 指南](docs/FORKING.md)、
[已知问题](KNOWN_ISSUES.md) 和 [更新记录](CHANGELOG.md)。

```
[Shared Screens / Widgets]          Prism (this repo)
        │                           top.fpsmaster.prism:prism
        │  UiFrame + Theme/Metrics  ── 纯 Java 8，无 MC 依赖
        ▼
     UiHost / Canvas / Input         Edge 实现 ↔ Nova 实现
        │                           GL11 / GuiGraphics / PoseStack / submit-node
        ▼
   Minecraft / LWJGL / Platform
```

---

## 特性

* **Minecraft-free** — `group = top.fpsmaster`, `artifactId = prism`，只依赖 JDK 8，不触碰任何游戏类。可被任意渲染后端驱动，也可在单测里用 `Java2D` 直跑。
* **Immediate scaffold** — 无 retained 组件树。每帧 `new UiFrame(host, theme)` → 调 `Shared*` / `Chrome` 即画即测，命中测试由调用方通过 `Input.consumePressInBounds` 消费。
* **跨版本** — Prism 坐标系与渲染语义固定，版本差异收敛在 `UiHost/Canvas` 实现层。Nova 侧以 Stonecutter 单源码树覆盖 `1.19.2 / 1.20.1 / 1.21.1 / 1.21.8 / 1.21.11`，Edge 侧以 `ScaledGuiScreen` 适配 `1.8.9`。
* **跨加载器** — 不绑定 Fabric / Forge / NeoForge。宿主只要实现 `UiHost`（画布、输入、字体、可选的毛玻璃与 WebView 占位）即可接入。
* **可主题化** — `Theme` / `Metrics` / `Argb` 集中管理色板、圆角、间距；`Theme.glass()` 在宿主未启用 blur 时自动回落到实色。
* **工程化** — Java 8 bytecode（`release = 8`），UTF-8 编译，`withSourcesJar()`，JitPack 发布，与 `Cadence (music-api)` 同一套分发模型。

## 包结构

```
top.fpsmaster.prism.canvas   Canvas, FontHandle, ImageHandle    // 渲染后端抽象
top.fpsmaster.prism.host     UiHost                             // 宿主胶水层
top.fpsmaster.prism.input    Input, PointerEvent, FrameInput, Keys
top.fpsmaster.prism.theme    Theme, Metrics, Argb
top.fpsmaster.prism.widget   UiFrame, Chrome, TextBox, Scroll    // 原子组件
top.fpsmaster.prism.screen   SharedMainMenu, SharedClickGui,     // 跨端共享屏幕
                             SharedBackgrounds, SharedMusic,
                             SharedConfigProfiles, … + *Bridge
top.fpsmaster.prism.geom     Hit
top.fpsmaster.prism.anim     Anim
top.fpsmaster.prism.icon     GlyphIcons
```

`widget` 只负责绘制，不持有状态；`screen/Shared*` 承载布局与交互编排；`*Bridge` 由宿主注入导航与业务数据。

## 坐标系

> **1 toolkit unit = 1 Edge GUI unit = prototype CSS px / 2**

原型见 `FPSMaster-Edge/docs/prototypes/edge-ui.css`。所有 `Canvas` 坐标、`*Bridge` 布局、点击命中均使用该单位，宿主负责在 `UiHost.width()/height()` 与实际帧缓冲之间做缩放。

## 快速开始

### 1. 引入

```kotlin
// JitPack
repositories { maven("https://jitpack.io") }

dependencies {
    implementation("com.github.FPSMasterTeam:fpsmaster-prism:<tag-or-commit>")
    // 或 vendor / 本地 Maven：top.fpsmaster:prism:0.3.0
}
```

```gradle
// Gradle (Edge/Nova 已内置)
implementation("top.fpsmaster:prism:0.3.0")
```

### 2. 实现 UiHost

```java
class MyHost implements UiHost {
    private final MyCanvas canvas = new MyCanvas();
    private final FrameInput input = new FrameInput();
    public Canvas canvas() { return canvas; }
    public Input input() { return input; }
    public FontHandle font(int size) { return cache.get(size); }
    public float width() { return scaledWidth; }
    public float height() { return scaledHeight; }
    public boolean blurEnabled() { return true; }
    public void blurBehind(float x, float y, float w, float h, float r) { /* platform blur */ }
    public ImageHandle image(String id) { return atlas.get(id); }
}
```

### 3. 每帧驱动

```java
void render(float mouseX, float mouseY) {
    host.input().beginFrame(mouseX, mouseY);
    UiFrame ui = new UiFrame(host, Theme.DARK);
    SharedMainMenu.render(ui, bridge); // 或直接用 Chrome.button / Chrome.card
    if (ui.clicked(x, y, w, h)) { /* ... */ }
}
```

参考实现：`FPSMaster-Edge/src/main/java/top/fpsmaster/ui/kit/EdgeHost.java` · `FPSMaster-Nova/src/main/kotlin/top/fpsmaster/ui/kit/NovaHost.kt`；单测对照 `fpsmaster-prism/src/test/java/top/fpsmaster/prism/test/HeadlessHost.java`。

### 4. 输入映射（宿主必须做）

* 文本：键盘与输入法提交的文字都走 `FrameInput.type(...)`（控制字符由 `TextBox` 过滤）。
* 编辑键：`Keys.BACKSPACE / DELETE / LEFT / RIGHT / HOME / END`；Ctrl（macOS 为 Cmd）+A/C/X/V 分别映射成 `Keys.SELECT_ALL / COPY / CUT / PASTE`，不要再当成字母输入。
* 选择：每帧 `setKeyDown(Keys.SHIFT, 任一 Shift 是否按下)`。
* 剪贴板：`Input.clipboard()` / `setClipboard()` 接到系统剪贴板。自己实现 `Input` 的宿主直接读写系统剪贴板；直接用 `FrameInput` 的宿主调用 `setClipboardBackend(读, 写)`。遮蔽（密码）输入框不会复制或剪切。
* 字体或资源重载后调用 `TextFit.clearCache()`。

### 5. 变换与模态

屏幕内需要命中测试的变换走 `UiFrame.pushTransform / translate / scale / popTransform`，不要直接调 `canvas()`，命中测试才会跟着画面。模态弹窗底下的内容用 `ui.setInputEnabled(false)` 绘制。

## 共享屏幕

| 屏幕 | 共享实现 | 宿主 Bridge |
|---|---|---|
| 主菜单 | `SharedMainMenu` | `MenuBridge` |
| ClickGUI | `SharedClickGui` | `ClickGuiBridge` |
| 背景/封面 | `SharedBackgrounds` | `BackgroundsBridge` |
| 音乐 | `SharedMusic` | `MusicBridge` |
| 配置档案 | `SharedConfigProfiles` | `ConfigProfilesBridge` |
| 账号 | `SharedAccountOverlay` | — |

新增共享屏幕：Prism 内新增 `SharedXxx + XxxBridge`，两端各自实现 `XxxBridge` 并用同一个 `UiFrame` 渲染。

## 构建与发布

```bash
./gradlew build test publishToMavenLocal # JDK 21，输出 Java 8 字节码
./gradlew test                          # 单测（含 Java2D 黄金对照）
```

* `java { sourceCompatibility = 1.8 }`, `options.release = 8`
* JitPack：`com.github.FPSMasterTeam:fpsmaster-prism:<tag-or-commit>`，`jitpack.yml` 已配置 `openjdk21` 构建

## 0.3.0 离线 API 迁移

- 删除 `SharedSignIn`、`SignInBridge` 和 `MenuBridge` 的 FPSMaster 账号方法。
- 饰品全部可装备；删除购买、余额、登录、远程同步状态 API，以及购买弹窗的 `blocking()` / `closeDialog()`。
- `CosmeticsBridge.Item` 两个构造器均删除 `price`、`owned` 参数和访问器，保留 `equipped`、`builtin` 与缩放策略。
- 宿主新增语言键 `cosmetics.empty`（没有本地饰品）、`cosmetics.builtin`（内置）；不再绘制商城或已拥有标签。
- 产物位于 `build/libs/`，Maven 坐标 `top.fpsmaster:prism:0.3.0`。归档宿主应将 jar、sources jar 和 POM 纳入自己的 `vendor/maven`，不要依赖开发机的 Maven 缓存。
- 已下载构建依赖后可运行 `./gradlew --offline build test`；干净机器首次构建仍需公开 Gradle/JUnit 依赖，不能声称全新 clone 可零缓存离线构建。

## 从 fpsmaster-ui 迁移

`fpsmaster-ui` 已重命名为 **Prism**：

| 旧 | 新 |
|---|---|
| `FPSMasterTeam/fpsmaster-ui` | `FPSMasterTeam/fpsmaster-prism` |
| `top.fpsmaster:ui:0.1.0` | `top.fpsmaster:prism:0.1.0` |
| `top.fpsmaster.uikit.*` | `top.fpsmaster.prism.*` |
| `rootProject.name = "fpsmaster-ui"` | `rootProject.name = "fpsmaster-prism"` |

批量替换：`s/top.fpsmaster.uikit/top.fpsmaster.prism/g` + `s/top.fpsmaster:ui/top.fpsmaster:prism/g`。

## 许可

MIT © FPSMaster Team — 见 [LICENSE](LICENSE)。
