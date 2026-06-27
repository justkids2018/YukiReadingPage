# Task 4 SPEC

## Task

新增本地开发和本地部署脚本入口。

## Scope

- 新增 `scripts/local_dev/start.sh`
- 新增 `scripts/local_dev/stop.sh`
- 新增 `scripts/local_dev/status.sh`
- 新增 `scripts/local_dev/logs.sh`
- 同步更新 `docs/engineering/local-development.md`

## Out Of Scope

- 不自动启动 `cargo run` 或 `npm run dev`
- 不新增数据库迁移脚本
- 不执行破坏性 docker volume 删除

## Verification

- `bash -n scripts/local_dev/*.sh`
- `docker compose -f docker-compose.local.yml config`
- `./scripts/local_dev/status.sh`
