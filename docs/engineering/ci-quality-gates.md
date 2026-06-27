# CI 与质量门禁

## 目标

把基础质量检查放进 GitHub Actions，防止代码、文档、部署入口漂移。

## 目标工作流

| Workflow | 作用 |
|---|---|
| `.github/workflows/ci-validate.yml` | PR 和 push 的 Rust/Web/Admin 构建校验 |
| `.github/workflows/docker-release.yml` | 主分支或手动触发的镜像构建和服务器部署 |

不新增：

- Android release workflow
- iOS release workflow
- Flutter validate workflow

## CI 校验项

后端：

- `cargo fmt --check`
- `cargo check`
- `cargo test`，如测试环境可用

H5：

- `npm ci`
- `npm run build`

Admin：

- `npm ci`
- `npm run build`

## 部署门禁

部署 workflow 应检查：

- 必要 secrets 是否存在。
- 镜像 tag 是否明确。
- 静态产物是否构建成功。
- 部署脚本是否存在并可执行。
- 发布摘要包含镜像、commit、目标服务器和 URL。

## 禁止路径

CI 或 review 应阻止以下内容进入提交：

- `node_modules/`
- `dist/`
- `target/`
- `.env`
- 证书、私钥、真实 token
- 移动端工程目录

## 后续增强

- 检查后端路由变更是否同步 `docs/api/`。
- 检查 deploy secrets 清单是否和 workflow 一致。
- 增加部署 dry-run。
- 增加 compose 配置校验。
