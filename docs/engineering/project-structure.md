# 项目结构与事实源

## 目标

统一回答“文件应该放哪里”，避免 API、部署、文档、脚本在多个目录重复存在。

## 事实源规则

| 资产类型 | 唯一事实源 | 说明 |
|---|---|---|
| 系统架构 | `docs/architecture.md` | Web/Admin/Server 如何协作 |
| API 契约 | `docs/api/` | Server/Web/Admin 共享接口标准 |
| 工程规则 | `docs/engineering/` | 项目结构、开发、文档、CI、Agent 规则 |
| 部署运维 | `docs/deployment/` | 本地部署、服务器部署、GitHub workflow、secrets |
| 后端实现 | `yuki-server/src/` | Rust API、领域、用例、适配器 |
| 后端迁移 | `yuki-server/migrations/` | MVP 阶段的 sqlx 迁移事实源 |
| 后端配置示例 | `yuki-server/.env.example` | 只提交示例，不提交真实 `.env` |
| 学习者 H5 | `yuki-web/src/` | 用户拍照、OCR 确认、阅读页 |
| 管理后台 | `yuki-admin/src/` | 内部任务审核和管理页面 |
| 本地脚本 | `scripts/local_dev/` | 本地启动、停止、状态、日志 |
| 发布脚本 | `scripts/deploy-release/` | 服务器部署两步法 |
| CI/CD | `.github/workflows/` | 校验、构建、发布、部署编排 |

## 根 `docs/` 边界

根 `docs/` 只放跨子项目共享信息和项目级规则：

- API 契约
- 系统架构
- 工程规则
- 部署运维
- 项目级流程说明

不要把某个子项目的内部实现细节长期放在根 `docs/`。

## 子项目文档边界

子项目文档只放内部实现细节：

- `yuki-server/docs/`：后端模块设计、数据库实现、排障说明。
- `yuki-web/docs/`：H5 页面、组件、状态、资源说明。
- `yuki-admin/docs/`：Admin 页面、组件、内部操作说明。

子项目文档不能定义跨端 API 契约。接口以 `docs/api/` 为准。

## 不在项目内新增

- Android 工程
- iOS 工程
- Flutter 工程
- React Native 工程
- 移动端发布 workflow

## 生成物和本地文件

以下内容不进入 git：

- `node_modules/`
- `dist/`
- `target/`
- `.env`
- 证书、私钥、真实部署配置
- 本地日志、临时文件、运行缓存

如需共享配置，提交 `.env.example` 或文档说明。
