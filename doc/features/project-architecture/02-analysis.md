# 项目架构整理现状分析

## 分析范围

- 当前项目：`/Users/qisd/Documents/development/my_project/YukiReadingPage`
- 参考项目：`/Users/qisd/Documents/development/my_project/kiki_chain`
- 本轮目标：整理项目架构、开发规则、文档规则、本地部署、服务器部署、GitHub Actions workflow。
- 明确排除：移动端工程、Android/iOS/Flutter 发布链路、`kiki_chain` 业务逻辑直接迁移。

## 当前 Yuki Reading 结构

```text
YukiReadingPage/
├── README.md
├── agent.md
├── docs/
│   └── architecture.md
├── doc/features/project-architecture/
│   ├── 01-requirement.md
│   └── 02-analysis.md
├── docker-compose.local.yml
├── docker-compose.prod.yml
├── nginx/
├── yuki-server/
│   ├── Dockerfile
│   ├── migrations/
│   └── src/
├── yuki-web/
└── yuki-admin/
```

当前已经形成三部分主体：

- `yuki-web`：学习者 H5 页面，Vue + Vite。
- `yuki-admin`：内部管理后台，Vue + Vite。
- `yuki-server`：Rust API，按 `core/adapters/framework/shared` 分层。

现有部署雏形：

- `docker-compose.local.yml`：只启动 PostgreSQL。
- `docker-compose.prod.yml`：启动 PostgreSQL、server、nginx，并挂载 `yuki-web/dist` 与 `yuki-admin/dist`。
- `yuki-server/Dockerfile`：构建 Rust server 镜像。
- `nginx/`：已有 nginx 配置入口。

缺口：

- 没有 `.github/workflows/`。
- 没有统一 `scripts/local_dev/` 和 `scripts/deploy-release/` 入口。
- 没有 `docs/engineering/` 规则体系。
- 没有 `docs/deployment/` 本地部署和服务器部署运行手册。
- `agent.md` 已有项目规则，但还不是完整工程规则入口。
- `README.md` 同时包含新架构说明和旧静态原型说明，需要收口。

## `kiki_chain` 可借鉴结构

`kiki_chain` 的工程体系比较完整：

```text
kiki_chain/
├── AGENTS.md
├── .ai/dev-prompts/
├── .github/workflows/
│   ├── ci-validate.yml
│   ├── docker-release.yml
│   ├── android-release.yml
│   ├── ios-release.yml
│   └── product-static-sites-release.yml
├── docs/
│   ├── engineering/
│   ├── deployment/
│   ├── api/
│   └── architecture/
├── scripts/
│   ├── local_dev/
│   └── deploy-release/
├── kiki_server/
├── kiki_admin/
└── kiki_web/
```

适合 Yuki 直接借鉴的思想：

- 根规则入口只做导航，详细规则放 `docs/engineering/`。
- 根 `docs/` 放跨项目共享文档，子项目内部文档放各自目录。
- GitHub Actions 只做 CI/CD 编排，部署细节收敛到 `scripts/deploy-release/`。
- 本地开发脚本统一放 `scripts/local_dev/`，避免临时拼命令。
- 发布采用两步法：先构建/生成产物，再由服务器拉镜像并启动。
- 每类事实源只有一个位置，脚本和文档引用事实源，不复制事实源。

需要改造后借鉴的部分：

- `kiki_chain` 的用户端是 Flutter；Yuki 的用户端是 Vue H5，不迁移 Flutter 架构规则。
- `kiki_chain` 的 CI 包含 Flutter、Android、iOS；Yuki 只需要 Rust + Node/Vite + Docker。
- `kiki_chain` 的云厂商 profile 偏腾讯云和 Kiki 域名；Yuki 需要替换项目名、镜像名、域名、端口和健康检查。
- `kiki_chain` 有较重的数据库事实源收口；Yuki 当前只有 `yuki-server/migrations/`，MVP 阶段可先保持轻量，后续再决定是否新增 `yuki-server/database/`。

明确不迁移：

- `.github/workflows/android-release.yml`
- `.github/workflows/ios-release.yml`
- `kiki_web/android/`
- `kiki_web/ios/`
- Flutter 专属 DDD 文档和移动端签名文档
- `kiki_chain` 具体业务 API、数据库表和页面实现

## 受影响模块

| 模块 | 当前状态 | 整理方向 |
|---|---|---|
| 根规则入口 | `agent.md` 存在，内容偏实现规则 | 改为工程规则入口，链接架构、开发、文档、部署规则 |
| README | 有新架构和旧静态原型说明混杂 | 收口为项目入口、服务组成、本地启动、部署入口 |
| docs | 只有 `docs/architecture.md` | 增加 `docs/engineering/`、`docs/deployment/`、`docs/api/` 入口 |
| doc/features | 当前流程产物放在单数 `doc/` | 本轮保留已有流程产物，项目规则中约定长期项目文档使用 `docs/` |
| yuki-server | Clean Architecture 雏形清晰 | 保持 `core/adapters/framework`，补充 API/数据库/测试规则 |
| yuki-web | Vue H5 雏形 | 保持 H5，不引入移动端工程 |
| yuki-admin | Vue Admin 雏形 | 保持内部后台边界 |
| Docker 本地 | 只启动 PostgreSQL | 后续可加脚本统一启动 DB、server、web、admin |
| Docker 生产 | 本地 build server，挂载 dist | 改为适配镜像发布和服务器部署的结构 |
| GitHub Actions | 缺失 | 新增 CI 校验和 Docker 发布/服务器部署 workflow |

## 开发规则差异

当前 Yuki 规则重点：

- 后端使用简洁 DDD + Clean Architecture。
- domain rules 放 `yuki-server/src/core`。
- framework wiring 放 `yuki-server/src/framework`。
- 外部集成放 `yuki-server/src/adapters`。
- Provider 必须通过 ports/adapters，HTTP handler 不直接调用云厂商。

需要补齐：

- API 文档先行规则：接口变更必须同步 `docs/api/`。
- 前端规则：H5 和 Admin 分开，组件、状态、接口调用不互相泄漏。
- 部署规则：workflow 编排与部署脚本分离，生产危险操作必须确认。
- 测试规则：Rust 至少 `cargo check/test`，前端至少 `npm run build`，workflow 变更至少做 YAML/路径级验证。
- 配置规则：真实密钥不得提交，`.env.example` 保持完整。

## 文档规则差异

`kiki_chain` 文档规则可抽象为：

- `docs/api/` 是前后端共享 API 契约。
- `docs/architecture/` 或 `docs/architecture.md` 是系统架构事实源。
- `docs/engineering/` 放工程规则。
- `docs/deployment/` 放部署运行手册。
- 子项目内部实现细节放 `{project}/docs/`。
- 新增或修改功能时，相关文档必须随代码同步更新。

Yuki 当前需要定一个轻量版：

- 根项目长期文档统一放 `docs/`。
- 本轮 workflow 产物仍按流程保留在 `doc/features/project-architecture/`，不立即迁移，避免打断当前开发流水。
- 新增 API 或修改接口时，先更新 `docs/api/`。
- 改架构、规则、部署时，同步更新 `docs/engineering/` 或 `docs/deployment/`。
- README 只保留入口级说明，细节链接到 docs。

## 部署分析

### 本地部署

当前：

- `docker-compose.local.yml` 只启动 PostgreSQL。
- server、web、admin 需要手动分别启动。

建议：

- 新增 `scripts/local_dev/start.sh`、`stop.sh`、`status.sh`、`logs.sh`。
- 短期继续复用 `docker-compose.local.yml` 启动 PostgreSQL。
- 文档明确三端启动命令和端口。
- 不执行会清空数据的命令，不默认 `down -v`。

### 服务器部署

当前：

- `docker-compose.prod.yml` 已有 PostgreSQL、server、nginx。
- nginx 挂载 `yuki-web/dist` 和 `yuki-admin/dist`。
- server 仍通过服务器上的源码 build，不适合 GitHub Actions 镜像发布。

建议：

- 用 GitHub Actions 构建并推送 `yuki-server` 镜像。
- Web/Admin 可以先在 workflow 构建静态产物，再由部署脚本同步到服务器；后续也可拆成 nginx 静态镜像。
- 服务器部署脚本统一放 `scripts/deploy-release/`。
- workflow 只调用脚本，不把大量 SSH/compose 逻辑散写在 YAML 中。

### GitHub Actions

Yuki 应新增：

- `.github/workflows/ci-validate.yml`
  - Rust: `cargo fmt --check`、`cargo check`、可选 `cargo test`。
  - Web: `npm ci`、`npm run build`。
  - Admin: `npm ci`、`npm run build`。
- `.github/workflows/docker-release.yml`
  - push main 或手动触发。
  - 构建并推送 server 镜像到 GHCR。
  - 构建 web/admin 静态产物。
  - 调用 `scripts/deploy-release/step1-prepare.sh` 生成部署包。
  - 调用 `scripts/deploy-release/step2-deploy.sh` 执行服务器部署。

不新增：

- Android release workflow。
- iOS release workflow。
- Flutter validate workflow。

## 风险点

- 当前工作区已有大量未提交文件，架构整理要小步提交，避免混入无关构建产物。
- `yuki-web/dist`、`yuki-admin/dist`、`node_modules`、`yuki-server/target` 当前出现在工作区，需要 `.gitignore` 和提交边界重点检查。
- 服务器部署 secrets、远端目录、域名、镜像仓库尚未确认，workflow 需要用占位说明或可配置变量。
- 当前生产 compose 和未来镜像发布模式不完全一致，需要分阶段改，避免一次性改坏本地可运行链路。
- 数据库迁移事实源暂时是 `yuki-server/migrations/`，是否升级成 `yuki-server/database/` 需要单独评估。

## 建议优先级

1. 先补工程规则和文档规则：`agent.md`、`docs/engineering/`、`docs/deployment/`。
2. 再补 `.gitignore` 和 README，清晰排除构建产物与本地依赖。
3. 再新增 CI workflow，先验证 Rust/Node 构建。
4. 最后新增或整理 deploy-release 脚本与 docker-release workflow。

## 状态

DONE
