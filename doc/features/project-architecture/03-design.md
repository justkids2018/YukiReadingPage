# 项目架构、开发规则与部署体系设计

## 关联需求

- 需求文档：[01-requirement.md](01-requirement.md)
- 现状分析：[02-analysis.md](02-analysis.md)
- 需求 ID 覆盖：R-1 ~ R-8

## 整体方案

参考 `kiki_chain` 的工程体系，但只迁移适合 Yuki Reading 的 Web/Admin/Server/部署/规则部分。目标结构是：根入口轻量导航，工程规则放 `docs/engineering/`，部署说明放 `docs/deployment/`，本地和服务器部署脚本放 `scripts/`，GitHub Actions 负责校验、构建和触发部署。

本轮不引入移动端工程，不迁移 Flutter/Android/iOS 工作流，不直接迁移 `kiki_chain` 业务逻辑。

## 架构定位

本轮主要是工程架构整理，不改变业务分层：

- 后端继续遵守 `yuki-server/src/core`、`adapters`、`framework` 的 Clean Architecture 边界。
- Web/Admin 继续保持两个独立 Vue + Vite 子项目。
- 部署脚本和 workflow 不拥有业务逻辑，只编排构建、产物、远端启动和验证。
- 文档规则作为项目级事实源，不替代代码实现。

目标结构：

```text
YukiReadingPage/
├── AGENTS.md 或 agent.md              # Agent/开发规则入口
├── README.md                         # 项目入口说明
├── .github/workflows/
│   ├── ci-validate.yml               # Rust + Web + Admin 校验
│   └── docker-release.yml            # 镜像构建 + 服务器部署入口
├── docs/
│   ├── architecture.md               # 系统架构
│   ├── api/                          # API 契约
│   ├── engineering/                  # 开发、文档、CI、结构规则
│   └── deployment/                   # 本地部署和服务器部署手册
├── scripts/
│   ├── local_dev/                    # 本地启动/停止/状态/日志
│   └── deploy-release/               # 服务器部署两步法脚本
├── yuki-server/
├── yuki-web/
└── yuki-admin/
```

## 关键设计决策

### 决策 1：保留 `agent.md`，后续可再改名为 `AGENTS.md`

- 理由：当前仓库已有 `agent.md`，先增强内容可减少不必要文件移动。
- 备选方案：直接改为 `AGENTS.md`。这更贴近 `kiki_chain`，但会增加一次重命名和入口兼容问题。

### 决策 2：项目长期文档统一到 `docs/`，流程产物暂留 `doc/features/`

- 理由：本轮开发流程已经在 `doc/features/project-architecture/` 产生产物，立即迁移会增加噪音。
- 规则：长期架构、开发、文档、部署规范放 `docs/`；一次性任务过程记录可继续放 `doc/features/`。

### 决策 3：CI 和部署 workflow 分离

- 理由：PR 和普通 push 需要快速反馈，部署需要更严格的 secrets 和触发条件。
- 设计：
  - `ci-validate.yml`：检查 Rust、Web、Admin 构建。
  - `docker-release.yml`：主分支或手动触发，构建镜像/产物并调用部署脚本。

### 决策 4：服务器部署采用两步法

- 理由：与 `kiki_chain` 一致，GitHub Actions 和本地都能复用同一套脚本。
- 设计：
  - Step1：生成部署环境文件、版本号、静态产物清单。
  - Step2：同步产物到服务器，拉取镜像，执行 compose，做健康检查。

### 决策 5：MVP 阶段不重排数据库事实源

- 理由：Yuki 当前迁移目录简单，直接升级到 `database/` 事实源会扩大范围。
- 后续：当迁移数量增多或出现初始化脚本需求时，再单独做数据库体系收口。

## 数据模型

无数据库实体或表结构变更。

## 接口设计

无业务 API 变更。本轮只新增 API 文档规则入口，不定义新接口。

## 部署设计

### 本地部署

入口：

- `docker-compose.local.yml`：PostgreSQL。
- `scripts/local_dev/start.sh`：启动本地基础服务并提示后端/前端命令。
- `scripts/local_dev/status.sh`：查看 Docker 服务和常用端口。
- `scripts/local_dev/stop.sh`：停止本地 Docker 服务，不删除 volume。
- `scripts/local_dev/logs.sh`：查看本地 Docker 日志。

验证：

- `docker compose -f docker-compose.local.yml config`
- `./scripts/local_dev/status.sh`

### 服务器部署

入口：

- `docker-compose.prod.yml`
- `scripts/deploy-release/step1-prepare.sh`
- `scripts/deploy-release/step2-deploy.sh`
- `.github/workflows/docker-release.yml`

基本模型：

```text
GitHub Actions
  -> build yuki-server image
  -> build yuki-web / yuki-admin dist
  -> generate deploy artifacts
  -> ssh to server
  -> sync static assets and compose files
  -> docker compose pull/up
  -> health check
```

## 文档规则设计

根 `docs/`：

- `docs/architecture.md`：系统架构事实源。
- `docs/api/`：前后端共享 API 契约。
- `docs/engineering/`：项目结构、开发规则、文档规则、CI 规则。
- `docs/deployment/`：本地部署、服务器部署、GitHub workflow、secrets 清单。

子项目文档：

- `yuki-server/docs/`：后端内部实现细节。
- `yuki-web/docs/`：H5 内部实现细节。
- `yuki-admin/docs/`：Admin 内部实现细节。

## 风险与缓解

| 风险 | 概率 | 影响 | 缓解 |
|---|---|---|---|
| workflow secrets 尚未确定 | 中 | 高 | 文档先列 secrets 合同，脚本从环境变量读取 |
| 生产 compose 与镜像发布模式不一致 | 中 | 高 | 分阶段改，先配置验证，再实测部署 |
| 当前构建产物和依赖已出现在工作区 | 高 | 中 | 先补 `.gitignore`，提交时排除 `dist/node_modules/target` |
| 规则文档过重影响 MVP 速度 | 中 | 中 | 只迁移轻量规则，避免复制完整 Kiki 体系 |
| 服务器部署误操作 | 低 | 高 | 不默认删除 volume，不执行真实部署前需确认 |

## 不做什么

- 不新增移动端工程。
- 不新增 Android/iOS/Flutter workflow。
- 不执行真实服务器部署。
- 不删除现有文件或历史原型。
- 不迁移 Kiki 业务 API、数据库和页面。

## 验证方式

- 文档结构：检查 `docs/engineering/`、`docs/deployment/`、`docs/api/` 入口可读。
- 本地 compose：`docker compose -f docker-compose.local.yml config`。
- 生产 compose：`docker compose -f docker-compose.prod.yml config`。
- 后端：`cd yuki-server && cargo check`。
- Web：`cd yuki-web && npm run build`。
- Admin：`cd yuki-admin && npm run build`。
- workflow：检查 YAML 路径、触发条件、secrets 名称和脚本入口。

## 工程设计评审

### 结论

CONDITIONAL - 可以进入实现，但部署脚本和 workflow 必须按阶段接入，不能在未确认服务器信息前执行真实部署。

### 高风险

- 服务器部署 secrets、域名、远端目录尚未确认。处理：workflow 使用明确 secrets 合同，真实部署前人工确认。

### 中风险

- `docker-compose.prod.yml` 当前使用本地 build 和 dist 挂载，与镜像发布目标不完全一致。处理：先补文档和脚本入口，再单独调整 compose。
- 当前工作区已有构建产物和依赖目录。处理：优先补 `.gitignore` 和提交边界说明。

### 低风险

- `agent.md` 与常见 `AGENTS.md` 命名不一致。处理：本轮先保留，后续需要时再改名。

### 必改项

- 新增工程规则与文档规则，明确不做移动端。
- 新增 GitHub workflow 设计文档和 secrets 清单。
- 新增或整理本地部署、服务器部署入口文档。

### 建议项

- workflow 第一版先做 CI 校验，再接 docker release。
- 服务器部署脚本第一版支持 dry-run 或只生成产物，真实部署需手动确认。

## 状态

DONE_WITH_CONCERNS
