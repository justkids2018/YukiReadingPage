# 开发规则

## 后端规则

`yuki-server` 使用简洁 DDD + Clean Architecture：

| 层 | 路径 | 规则 |
|---|---|---|
| Domain | `yuki-server/src/core/entities` | 放领域实体和值对象 |
| Ports | `yuki-server/src/core/ports` | 放 repository、OCR、LLM、TTS 等接口 |
| Use Cases | `yuki-server/src/core/use_cases` | 编排业务流程 |
| HTTP | `yuki-server/src/adapters/http` | 路由、请求解析、响应映射 |
| Persistence | `yuki-server/src/adapters/persistence` | PostgreSQL repository 实现 |
| Providers | `yuki-server/src/adapters/providers` | 腾讯云、DeepSeek、TTS 等外部服务实现 |
| Framework | `yuki-server/src/framework` | 配置、依赖组装、启动 wiring |

硬规则：

- `main.rs` 保持薄，只负责加载配置、构建 app、启动服务。
- HTTP handler 调用 use case，不直接调用数据库或云厂商 SDK。
- 外部服务必须藏在 port/adapter 后面。
- 新增数据库迁移放 `yuki-server/migrations/`。
- 真实密钥不得写入代码、迁移或文档。

## H5 规则

`yuki-web` 是学习者 H5 页面：

- 只放面向学习者的拍照、OCR 确认、阅读和练习体验。
- 不放内部审核、运营、管理功能。
- API 调用以 `docs/api/` 为准。
- UI 以移动优先的 H5 体验为主，但不创建移动 App 工程。

## Admin 规则

`yuki-admin` 是内部管理后台：

- 只放任务审核、OCR/生成结果检查、运营管理等内部能力。
- 不复用 H5 页面作为后台页面。
- API 调用以 `docs/api/` 为准。
- 管理后台可以拥有自己的组件和状态，不与 H5 强行共享。

## API 开发流程

接口变更必须按顺序执行：

1. 更新 `docs/api/`。
2. 更新 `yuki-server` 实现。
3. 更新 `yuki-web` 或 `yuki-admin` 调用。
4. 执行构建或测试验证。

文档与代码冲突时，以 `docs/api/` 为准，除非当前任务明确是在修正文档。

## 配置规则

- 真实 `.env` 不提交。
- 必填配置要写进 `.env.example`。
- GitHub workflow 使用 GitHub Secrets。
- 服务器部署配置使用环境变量或远端 env 文件。

## 验证规则

后端变更优先验证：

```bash
cd yuki-server
cargo fmt --check
cargo check
cargo test
```

H5 变更优先验证：

```bash
cd yuki-web
npm run build
```

Admin 变更优先验证：

```bash
cd yuki-admin
npm run build
```

部署和脚本变更优先验证：

```bash
bash -n scripts/local_dev/*.sh
bash -n scripts/deploy-release/*.sh
docker compose -f docker-compose.local.yml config
docker compose -f docker-compose.prod.yml config
```

## 提交边界

- 不把 `node_modules`、`dist`、`target`、`.env` 加入提交。
- 不把移动端工程作为本项目的一部分提交。
- 一个提交尽量只覆盖一个任务或一类规则变更。
- 涉及部署、CI、数据库或规则变更时，同步更新文档。
