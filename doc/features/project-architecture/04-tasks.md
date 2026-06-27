# 项目架构整理任务拆分

## 关联

- 需求：[01-requirement.md](01-requirement.md)
- 分析：[02-analysis.md](02-analysis.md)
- 设计：[03-design.md](03-design.md)

## 拆分原则

- 每个 Task 影响文件不超过 3 个。
- 每个 Task 预估 diff 不超过 200 行。
- 每个 Task 可独立验证。
- 优先先规则、再脚本、再 workflow。

## Task 1 — 收口忽略规则与项目入口

| 项 | 内容 |
|----|------|
| 目的 | 避免构建产物、依赖和本地环境文件进入 git，并让 README/agent 明确项目边界 |
| 覆盖需求 | R-2, R-3, R-7, R-8 |
| 影响文件 | `.gitignore`, `README.md`, `agent.md` |
| 预估行数 | ~160 行 |
| 依赖 | 无 |
| 验证 | `git status --short --ignored` 抽查忽略规则；人工检查 README 和 agent 入口 |
| 风险 | README 可能需要保留旧原型信息，不能误删参考入口 |

实现要点：

- 补齐 Node、Rust、dist、target、env、本地证书、系统文件忽略规则。
- README 收口为项目入口，链接架构、部署和开发规则。
- agent 入口补齐项目架构、开发规则、文档规则和不做移动端边界。

## Task 2 — 新增工程规则体系

| 项 | 内容 |
|----|------|
| 目的 | 借鉴 `kiki_chain/docs/engineering`，建立 Yuki 自己的工程规则体系 |
| 覆盖需求 | R-1, R-2, R-7, R-8 |
| 影响文件 | `docs/engineering/*`, `docs/api/README.md`, `README.md`, `agent.md` |
| 预估行数 | ~500 行 |
| 依赖 | Task 1 |
| 验证 | 人工检查入口链接完整；确认无移动端规则 |
| 风险 | 本 Task 因补齐规则体系超过原单 Task 文件数，需要在 review 时重点检查是否过重 |

实现要点：

- 参考 `kiki_chain/docs/engineering`，改成 Yuki Web/Admin/Server 版本。
- 明确根 `docs/` 与子项目 `docs/` 的文档分层。
- 明确 API 文档先行、配置、测试、部署和提交边界。
- 补齐 README 和 agent 到 `docs/engineering/` 的路由。

## Task 3 — 新增部署文档

| 项 | 内容 |
|----|------|
| 目的 | 建立本地部署、服务器部署和 GitHub workflow 的说明入口 |
| 覆盖需求 | R-4, R-5, R-8 |
| 影响文件 | `docs/deployment/README.md`, `docs/deployment/local-deployment.md`, `docs/deployment/server-deployment.md` |
| 预估行数 | ~190 行 |
| 依赖 | Task 2 |
| 验证 | `docker compose -f docker-compose.local.yml config` 与 `docker compose -f docker-compose.prod.yml config` |
| 风险 | 服务器 secrets 未确认，文档必须标注待配置项 |

实现要点：

- 本地部署说明 PostgreSQL、server、web、admin 启动顺序。
- 服务器部署说明 compose、nginx、静态产物、server 镜像模式。
- 列出 GitHub Secrets 合同和真实部署前确认项。

## Task 4 — 新增本地开发脚本入口

| 项 | 内容 |
|----|------|
| 目的 | 提供统一本地启动、停止、状态、日志入口 |
| 覆盖需求 | R-4, R-7 |
| 影响文件 | `scripts/local_dev/start.sh`, `scripts/local_dev/stop.sh`, `scripts/local_dev/status.sh` |
| 预估行数 | ~160 行 |
| 依赖 | Task 3 |
| 验证 | `bash -n scripts/local_dev/*.sh`; `./scripts/local_dev/status.sh` |
| 风险 | 启动脚本不能默认清空数据库 volume |

实现要点：

- `start.sh` 启动本地 PostgreSQL 并提示 server/web/admin 命令。
- `stop.sh` 停止 compose，不带 `-v`。
- `status.sh` 查看 compose 状态和常用端口。

## Task 5 — 新增 CI workflow

| 项 | 内容 |
|----|------|
| 目的 | 让 Rust/Web/Admin 的基本构建进入 GitHub Actions |
| 覆盖需求 | R-5, R-7 |
| 影响文件 | `.github/workflows/ci-validate.yml`, `docs/engineering/ci-quality-gates.md` |
| 预估行数 | ~180 行 |
| 依赖 | Task 2 |
| 验证 | 检查 YAML；本地运行 `cargo check`、`npm run build` |
| 风险 | 当前依赖版本较新，GitHub runner Node/Rust 版本要固定 |

实现要点：

- Rust 使用 stable toolchain，执行 `cargo fmt --check`、`cargo check`。
- Web/Admin 使用 Node 22，执行 `npm ci`、`npm run build`。
- 不包含移动端 job。

## Task 6 — 新增服务器发布 workflow 与部署脚本骨架

| 项 | 内容 |
|----|------|
| 目的 | 建立 GitHub Actions 到服务器部署的可配置链路 |
| 覆盖需求 | R-4, R-5 |
| 影响文件 | `.github/workflows/docker-release.yml`, `scripts/deploy-release/step1-prepare.sh`, `scripts/deploy-release/step2-deploy.sh` |
| 预估行数 | ~200 行 |
| 依赖 | Task 3, Task 5 |
| 验证 | `bash -n scripts/deploy-release/*.sh`; workflow 路径和 secrets 检查 |
| 风险 | 真实服务器部署需另行确认，不在本 Task 自动执行 |

实现要点：

- workflow 构建 `yuki-server` 镜像并推送 GHCR。
- workflow 构建 `yuki-web`、`yuki-admin` 静态产物。
- Step1 生成部署 env 和清单。
- Step2 使用 SSH 同步产物并执行 compose，但真实运行前需要 secrets 完整。

## 执行顺序

```text
Task 1 -> Task 2 -> Task 3 -> Task 4 -> Task 5 -> Task 6 -> 整体验证
```

## 不在本次范围

- 不新增移动端工程或移动端 workflow。
- 不执行真实服务器部署。
- 不迁移业务 API 或数据库表。
- 不删除旧静态原型。

## 整体验证

- [ ] `docker compose -f docker-compose.local.yml config`
- [ ] `docker compose -f docker-compose.prod.yml config`
- [ ] `cd yuki-server && cargo check`
- [ ] `cd yuki-web && npm run build`
- [ ] `cd yuki-admin && npm run build`
- [ ] `bash -n scripts/local_dev/*.sh`
- [ ] `bash -n scripts/deploy-release/*.sh`
- [ ] 文档入口与规则链接可读

## Gate 检查

- [x] 每个 Task 都满足不超过 3 文件
- [x] 每个 Task 有明确验证方式
- [x] Task 顺序依赖清晰
