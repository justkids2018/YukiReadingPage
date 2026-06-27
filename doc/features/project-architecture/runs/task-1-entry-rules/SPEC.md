# Task 1 SPEC

## Task

收口忽略规则与项目入口。

## Scope

- 更新 `.gitignore`，排除依赖、构建产物、Rust target、本地运行文件和 secrets。
- 更新 `README.md`，作为项目入口说明 Web/Admin/Server、本地开发、部署和静态原型。
- 更新 `agent.md`，补充项目架构、开发规则、文档规则、部署规则和不做移动端边界。

## Out Of Scope

- 不新增 GitHub workflow。
- 不新增部署脚本。
- 不执行真实部署。
- 不删除现有原型和构建产物。

## Verification

- `git status --short --ignored`
- `git diff --stat -- .gitignore README.md agent.md`
