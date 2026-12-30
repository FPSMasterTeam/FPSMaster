# Fork 与重新发布

1. 保留 MIT LICENSE 和版权声明，检查第三方资源及图标来源。
2. 在 `settings.gradle.kts` 改仓库项目名，在 `build.gradle.kts` 改
   `group`、`version` 和 publication 的 `artifactId`。
3. 如需改包名，统一替换 `top.fpsmaster.prism`、宿主 imports 与测试。
   这是普通库，没有 modid、Azure client id 或更新服务。
4. 用 JDK 21 执行 `./gradlew --no-daemon --max-workers=2 build test publishToMavenLocal`。
   缓存完整后可加 `--offline`；不是零缓存离线构建。
5. 推荐把 jar、sources jar、POM 放进消费方 `vendor/maven/<group路径>/<artifact>/<version>/`。
   宿主声明该 Maven 仓库，并更新依赖坐标；不要只依赖开发者的 mavenLocal。
6. 如选择 JitPack，替换 README 仓库链接与 `com.github.<owner>:<repo>:<tag-or-commit>`，
   检查 `jitpack.yml` 的 JDK。自行授权发布自己的 tag，不要复用原团队命名。

本次归档仅备份 `final/release`，没有创建 tag、Release 或上传远端 Maven 产物。
Fork 需在真实宿主验证缩放、输入法、剪贴板和渲染，不以无头测试代替真机测试。
