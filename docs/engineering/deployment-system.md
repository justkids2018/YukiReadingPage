# 部署体系与 GitHub Actions

## 目标

Yuki Reading 需要同时支持本地部署和服务器部署。GitHub Actions 负责编排校验、构建、镜像发布和部署入口，具体部署逻辑收敛到脚本和 compose 文件。

## 发布模型

采用两步法：

```text
Step 1: 构建镜像和静态产物，生成部署清单
Step 2: 同步产物到服务器，拉镜像，启动服务，执行健康检查
```

## 目录职责

| 路径 | 职责 |
|---|---|
| `.github/workflows/` | CI/CD 触发、构建和部署编排 |
| `scripts/deploy-release/` | 服务器发布脚本、部署清单、远端执行逻辑 |
| `scripts/remote_service/` | 远端服务状态、日志和单服务重启 |
| `scripts/git/commit-push.sh` | 只提交明确路径，可选推送当前分支 |
| `docker-compose.prod.yml` | 服务器运行编排 |
| `nginx/` | nginx 配置 |
| `docs/deployment/` | 部署运行手册和 secrets 清单 |
| `yuki-server/Dockerfile` | 后端镜像构建 |
| `yuki-web/dist` | H5 静态产物，生成物不入 git |
| `yuki-admin/dist` | Admin 静态产物，生成物不入 git |

当前产物模型为：后端使用 `DEPLOY_BACKEND_IMAGE` 指定的镜像，H5 和 Admin
由 Step 1 本地构建静态文件并同步，Nginx 统一提供静态页面和 API 反向代理。

## GitHub Actions 职责

GitHub Actions 可以做：

- Rust/Node 校验
- 构建 `yuki-server` 镜像
- 构建 H5/Admin 静态产物
- 推送镜像到 GHCR
- 生成部署清单
- 调用部署脚本
- 输出发布摘要

GitHub Actions 不应该：

- 在 YAML 中堆大量远端部署命令
- 写死真实密钥
- 默认删除远端目录或数据库 volume
- 引入移动端 release job

## Secrets 合同

服务器部署 workflow 至少需要：

| Secret | 用途 |
|---|---|
| `DEPLOY_SERVER_IP` | 服务器 IP 或域名 |
| `DEPLOY_SSH_USER` | SSH 用户 |
| `DEPLOY_SSH_PRIVATE_KEY` | SSH 私钥 |
| `DEPLOY_REMOTE_DIR` | 远端部署目录 |
| `GHCR_USERNAME` | 服务器拉私有镜像时使用 |
| `GHCR_READ_TOKEN` | 服务器拉私有镜像时使用 |

具体云厂商、域名和证书配置写入 `docs/deployment/`。

## 发布安全边界

以下操作必须单独确认：

- `docker compose down -v`
- 删除数据库 volume
- 删除远端生产目录
- 执行不可回滚 SQL
- 修改生产部署脚本后立即上线
- force push 触发生产发布

## 验证要求

部署相关变更至少验证：

```bash
docker compose -f docker-compose.prod.yml config
bash -n scripts/deploy-release/*.sh
```

真实服务器部署前必须确认 secrets、远端目录、域名、镜像仓库和回滚方案。
