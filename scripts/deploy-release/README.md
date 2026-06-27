# Yuki Reading 发布脚本

发布采用两步法：本地生成可审计产物，再同步到远端并启动服务。

## 配置

```bash
cp scripts/deploy-release/profiles/example.env scripts/deploy-release/profiles/default.env
```

编辑 `default.env`。该文件包含服务器信息和运行密钥，已被 Git 忽略。

## 发布

```bash
./scripts/deploy-release/step1-prepare.sh
./scripts/deploy-release/step2-deploy.sh
```

确认目标服务器后，也可用 `./scripts/deploy-release/deploy.sh` 连续执行。Step 1
构建两套前端并生成 latest 和时间戳快照；Step 2 同步 latest、拉取后端镜像并
执行 `docker compose up -d`。脚本不会删除容器卷。

## 远程服务管理

```bash
./scripts/remote_service/status.sh
./scripts/remote_service/logs.sh '' server
./scripts/remote_service/restart.sh '' server
```

## 提交与推送

```bash
./scripts/git/commit-push.sh 'feat: add release scripts' -- scripts docs
./scripts/git/commit-push.sh --push 'feat: add release scripts' -- scripts docs
```

脚本只暂存 `--` 后明确列出的路径，不会自动执行 `git add .`。
