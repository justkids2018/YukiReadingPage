# API 文档

`docs/api/` 是 Yuki Reading 的前后端共享 API 契约。

## 目录

```text
docs/api/
├── README.md
├── endpoints/
└── schemas/
```

## 编写规则

每个接口文档应包含：

- 接口描述
- 请求方法和路径
- 请求参数
- 响应结构
- 请求示例
- 响应示例
- 错误码
- 鉴权要求

## 变更规则

新增或修改接口时，先更新本目录，再更新 `yuki-server`、`yuki-web` 或 `yuki-admin`。
