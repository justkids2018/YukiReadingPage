# 文档规则

## 目标

让需求、架构、接口、部署和开发规则都有明确位置，避免文档散落、重复和过期。

## 目录分层

```text
docs/
├── architecture.md
├── api/
│   ├── README.md
│   ├── endpoints/
│   └── schemas/
├── engineering/
└── deployment/

doc/features/
└── <feature>/
```

## 根 `docs/`

根 `docs/` 放长期有效的项目级文档：

- 系统架构
- API 契约
- 工程规则
- 部署运行手册
- 项目级运维说明

## `doc/features/`

`doc/features/` 放一次性功能开发过程记录：

- 需求
- 分析
- 设计
- 任务拆分
- 测试结果
- review 和 PR 草稿
- 每个 Task 的运行证据

这些文档用于审计开发过程，不替代长期工程规则。长期规则要沉淀回 `docs/`。

## 子项目文档

子项目内部实现细节放各自目录：

- `yuki-server/docs/`
- `yuki-web/docs/`
- `yuki-admin/docs/`

子项目文档可以解释“怎么实现”，但不能定义跨端接口合同。

## 命名规则

- 目录和文件优先使用小写字母和连字符。
- 文件名要表达内容，例如 `server-deployment.md`。
- 避免空格、临时后缀和无意义编号。
- 流程产物可以使用 `01-requirement.md` 这种有序命名。

## 强制更新场景

以下变更必须同步文档：

- 新增或修改 API：更新 `docs/api/`。
- 修改项目结构：更新 `docs/engineering/project-structure.md`。
- 修改开发规则：更新 `docs/engineering/development-rules.md`。
- 修改部署流程或 secrets：更新 `docs/deployment/`。
- 修改 GitHub Actions：更新 `docs/engineering/ci-quality-gates.md` 或部署文档。
- 修改架构边界：更新 `docs/architecture.md`。

## 文档质量要求

每份长期文档至少说明：

- 目标
- 适用范围
- 规则或操作步骤
- 验证方式或检查点
- 不在范围内的内容

## AI Agent 使用规则

当任务涉及文档：

1. 先判断文档属于长期规则还是本次任务过程记录。
2. 长期规则写入 `docs/`。
3. 过程记录写入 `doc/features/<feature>/`。
4. 如果代码行为和文档不一致，要么改代码，要么改文档，不保留冲突。
