# FPSMaster Docs

FPSMaster 公开文档站，基于 [VitePress](https://vitepress.dev) 构建。

## 本地预览

从主仓进入 `docs/`。需要 Node.js 20 及以上。最终版本信息以[主仓说明](../README.zh-CN.md)为准。

```bash
npm ci
npm run docs:dev      # 启动开发服务器
npm run docs:build    # 构建静态站点
npm run docs:preview  # 本地预览构建产物
```

## 构建

运行 `npm run docs:build` 后，静态文件位于 `docs/.vitepress/dist/`。合仓后保留原有的 `/Docs/` 路径，原站点的部署工作流仅作历史参考。

## 许可证

本仓库以 Apache-2.0 许可证发布，见 [LICENSE](LICENSE)。
