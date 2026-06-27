# 本地开发与本地部署

## 目标

本地开发环境要清楚、可重复，并尽量复用服务器部署的事实源。

## 当前入口

| 入口 | 用途 |
|---|---|
| `docker-compose.local.yml` | 本地 PostgreSQL |
| `yuki-server/.env.example` | 后端本地配置示例 |
| `yuki-server` | Rust API |
| `yuki-web` | 学习者 H5 |
| `yuki-admin` | 内部管理后台 |

当前脚本入口：

```text
scripts/local_dev/
├── start.sh
├── stop.sh
├── status.sh
└── logs.sh
```

## 本地启动顺序

1. 启动 PostgreSQL。
2. 启动 `yuki-server`。
3. 启动 `yuki-web`。
4. 启动 `yuki-admin`。

```bash
docker compose -f docker-compose.local.yml up -d

cd yuki-server
cp .env.example .env
cargo run

cd yuki-web
npm install
npm run dev

cd yuki-admin
npm install
npm run dev
```

也可以通过统一入口启动全部服务。脚本会把应用 PID 和日志写到
`${TMPDIR:-/tmp}/yuki-reading/`：

```bash
./scripts/local_dev/start.sh
./scripts/local_dev/status.sh
./scripts/local_dev/logs.sh all
./scripts/local_dev/stop.sh
```

## 本地安全边界

- 不默认执行 `docker compose down -v`。
- 不默认删除数据库 volume。
- 不提交 `.env`。
- 不把本地端口、日志、缓存写死进代码。

## 验证要求

涉及本地 compose 或脚本时，至少验证：

```bash
docker compose -f docker-compose.local.yml config
```

涉及脚本时，至少验证：

```bash
bash -n scripts/local_dev/*.sh
```
