# Fork 与重新发布

1. 保留 MIT LICENSE；遵守音乐平台版权和服务条款，勿分发用户凭证。
2. `settings.gradle.kts` 修改项目名，`build.gradle.kts` 修改 group/version/artifactId；
   改包名时同步替换 `top.fpsmaster.music`、测试和宿主 imports。
3. README、构建徽章与 JitPack 链接替换为自己的仓库。JitPack 坐标为
   `com.github.<owner>:<repo>:<tag-or-commit>`，不同于本地 `top.fpsmaster:music-api`。
4. 用 JDK 21 构建 `./gradlew --no-daemon --max-workers=2 build test publishToMavenLocal`。
   维持 Java 8 字节码和 `-Xjdk-release=1.8`；宿主须提供 Kotlin 标准库与兼容 Gson。
5. 推荐把 jar、sources jar、POM 复制进宿主 vendor/maven 并固定版本。
   如自行发布 tag/Maven/Release，配置自己的目标与凭证，不能沿用团队发布身份。

这是数据客户端库而非 mod，没有 modid、Azure client id 或客户端更新源。
第三方平台请求常量与签名在平台客户端及 crypto 包中；接口变更后需要真实账号验证，
不要把绕过平台风控或会员限制当作兼容修复。
本次归档没有创建 tag 或发布远端产物。
