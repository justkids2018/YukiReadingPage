# API 契约规则

## 目标

API 是 `yuki-server`、`yuki-web`、`yuki-admin` 之间的共享合同。接口定义必须独立于任意单端实现。

## 唯一事实源

```text
docs/api/
├── README.md
├── endpoints/
└── schemas/
```

| 目录 | 用途 |
|---|---|
| `docs/api/endpoints/` | 接口路径、方法、参数、响应、错误码 |
| `docs/api/schemas/` | 跨端共享数据结构 |
| `docs/api/README.md` | API 文档编写规范 |

## 各端职责

| 项目 | 职责 |
|---|---|
| `yuki-server/` | 按 `docs/api/` 实现接口 |
| `yuki-web/` | 按 `docs/api/` 调用学习者接口 |
| `yuki-admin/` | 按 `docs/api/` 调用管理接口 |

## API 变更流程

1. 先更新 `docs/api/`。
2. 再更新后端实现。
3. 再更新 H5/Admin 调用。
4. 最后执行构建、测试或手动联调。

如果文档和实现冲突，以 `docs/api/` 为准，除非本次任务明确是修正文档。

## 接口文档必填内容

- 接口描述
- 请求方法和路径
- 请求参数
- 响应结构
- 请求示例
- 响应示例
- 错误码
- 鉴权要求

## Review 检查点

- 后端路由或响应结构变更时，必须检查 `docs/api/`。
- H5/Admin 接口调用变更时，必须检查 `docs/api/`。
- 新增接口没有文档时，不应进入提交。
