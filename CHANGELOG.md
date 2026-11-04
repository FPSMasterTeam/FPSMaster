# Changelog

## 0.1.3（最终版，停止维护日期：`<停止维护日期>`）

- 将 HTTP 404、410、5xx 分类为 `SERVICE_UNAVAILABLE`，提供 `userMessage` 和第三方服务说明。
- 网易云和 QQ 搜索结构异常不再伪装为空结果，保留合法空搜索响应。
- 二维码解析/授权失败、无效歌词及缺失播放地址响应显式抛出分类异常，便于宿主停止轮询并提示。
- 增加不可用接口与响应结构回归测试，补充宿主接入说明。
- 补充归档、构建、架构、fork 与已知问题文档；不发布新 tag 或远端产物。

## 0.1.1

- 修复：成员为 JSON `null`（JsonNull）时 `getAsJsonObject/getAsJsonArray` 抛 `ClassCastException` 导致取直链/歌词崩溃
  （真实响应里 `freeTrialInfo:null` 等很常见）。新增 `objOrNull()/arrOrNull()` 安全访问器并全面替换。

## 0.1.0

首个公开版本。从 FPSMaster-Nova 抽取的网易云 / QQ 音乐数据客户端。

- 网易云：搜索、播放直链、歌词（LRC + 翻译 + **YRC 逐字**）、二维码登录、登录态、每日推荐、用户歌单、歌单详情。
- QQ 音乐：搜索、播放直链（vkey）、歌词（LRC + 翻译）、排行榜、推荐歌单、歌单详情、扫码登录、手动 Cookie 登录、用户信息。
- 新增 `LyricParser`：把 LRC / 网易云 YRC 逐字歌词解析成带时间轴的 `LyricLine`（含逐字 `words` 与翻译对齐）。
- 拆除 Minecraft / mod 运行时耦合：日志改为 `MusicLog` SPI；`MusicCredentialStore` 改为路径注入的普通类。
- 回退到 **Java 8** API（`HttpURLConnection` 取代 `java.net.http`），可用于 1.8.9 Forge / Fabric 等旧环境。
- 唯一第三方依赖：Gson。
