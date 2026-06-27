# 工程规则入口

本文档目录定义 Yuki Reading 的项目结构、开发规则、文档规则、部署边界和自动化约定。目标是让人和 Agent 都按同一套事实源工作。

## 阅读顺序

| 场景 | 必读文档 |
|---|---|
| 判断文件应该放哪里 | [project-structure.md](./project-structure.md) |
| 开发后端、H5、Admin 或接口 | [development-rules.md](./development-rules.md) |
| 编写或更新项目文档 | [documentation-rules.md](./documentation-rules.md) |
| API 契约和前后端协作 | [api-contracts.md](./api-contracts.md) |
| 本地开发、本地部署、日志、状态 | [local-development.md](./local-development.md) |
| 服务器部署和 GitHub Actions | [deployment-system.md](./deployment-system.md) |
| CI 门禁和质量检查 | [ci-quality-gates.md](./ci-quality-gates.md) |
| Agent 协作和高风险操作 | [agent-collaboration.md](./agent-collaboration.md) |

## 核心原则

1. Yuki Reading 只包含 `yuki-web`、`yuki-admin`、`yuki-server` 和部署自动化，不新增移动端工程。
2. 每类资产只能有一个事实源；脚本和文档可以引用事实源，但不能复制第二份事实源。
3. API 契约放根 `docs/api/`，后端、H5、Admin 都以它为准。
4. 项目级架构、工程规则、部署规则放根 `docs/`。
5. 子项目内部实现细节放各自目录，例如 `yuki-server/docs/`、`yuki-web/docs/`、`yuki-admin/docs/`。
6. GitHub Actions 做编排，部署细节收敛到 `scripts/deploy-release/`。
7. 本地部署和服务器部署必须尽量复用同一套事实源，避免本地能跑、线上漏配置。
8. 高风险操作必须先说明影响范围、验证方式和回滚方案。

## 当前目标结构

```text
YukiReadingPage/
├── agent.md
├── README.md
├── docs/
│   ├── architecture.md
│   ├── api/
│   ├── engineering/
│   └── deployment/
├── scripts/
│   ├── local_dev/
│   └── deploy-release/
├── .github/workflows/
├── yuki-server/
├── yuki-web/
└── yuki-admin/
```

## 迁移策略

工程收口按四步执行：

1. 先写规则：更新 `agent.md`、`docs/engineering/`、`docs/deployment/`。
2. 再补脚本：新增本地部署和服务器部署入口。
3. 再加自动化：新增 CI 和发布 workflow。
4. 最后清理旧路径：确认没有引用、验证通过后再删除或移动历史文件。

当前仓库仍处于 MVP 阶段，优先保持简单、可验证、可回滚。
