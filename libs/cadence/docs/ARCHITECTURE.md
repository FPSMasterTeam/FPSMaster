# 架构

Cadence 是 Kotlin 编写、输出 Java 8 字节码的音乐数据客户端，不播放音频、不提供 UI。

## 数据流

宿主在后台线程调用 `MusicService`，按 `MusicSource` 分派给 `NeteaseMusicApi` 或
`QQMusicApi`。平台客户端使用 `crypto/` 组装签名和请求，通过 `http/MusicHttp`
访问第三方平台，解析为 `MusicModels`。歌词经 `lyric/LyricParser` 生成统一时间轴。
播放直链交给宿主播放器，网络/业务失败通过 `MusicApiException` 暴露。

- `MusicLog`：可注入日志 SPI，默认不输出。
- `store/MusicCredentialStore`：可选凭证持久化，目录由宿主注入。
- `src/test/`：模拟平台响应、本机 HTTP 及歌词解析测试，不保证真实平台接口可用。

## 扩展与边界

HTTP 客户端可注入，便于无外网测试。新增平台需显式扩展 source、模型转换和门面分派。
网络请求、二维码轮询、取消、错误提示与重试策略由宿主负责，不允许在渲染线程调用。
库不自动重试；二维码失败后宿主停止本次轮询，等待用户操作。
凭证不得写入日志、配置交换文件或公开 fixture。
