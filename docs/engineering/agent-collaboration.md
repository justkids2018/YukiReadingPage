# Agent 协作规则

## 目标

Codex、Claude、Copilot 和其他 Agent 必须读到同一套项目规则，避免不同工具按不同目录、不同发布流程工作。

## 当前入口

```text
agent.md
docs/engineering/README.md
README.md
```

后续如果新增 `AGENTS.md`、`CLAUDE.md` 或 `.github/copilot-instructions.md`，它们应委托到同一套 `docs/engineering/` 规则。

## 场景路由

| 场景 | 读取 |
|---|---|
| 判断文件归属 | `docs/engineering/project-structure.md` |
| 后端、H5、Admin 开发 | `docs/engineering/development-rules.md` |
| API 变更 | `docs/engineering/api-contracts.md` 和 `docs/api/` |
| 文档变更 | `docs/engineering/documentation-rules.md` |
| 本地部署 | `docs/engineering/local-development.md` |
| 服务器部署 | `docs/engineering/deployment-system.md` 和 `docs/deployment/` |
| CI 变更 | `docs/engineering/ci-quality-gates.md` |

## 高风险操作

以下操作不得自动执行，必须先说明影响范围、验证方式和回滚方案：

- 删除目录或大量移动文件
- 删除数据库 volume
- 执行破坏性 SQL
- 修改生产部署脚本并立即发布
- force push
- 回滚线上数据
- 真实服务器部署

## 执行顺序

涉及工程体系收口时：

1. 先更新文档和规则。
2. 再新增或调整脚本。
3. 再新增 CI/CD。
4. 最后清理旧路径。

每一步都要检查 diff，避免误改用户正在处理的文件。
