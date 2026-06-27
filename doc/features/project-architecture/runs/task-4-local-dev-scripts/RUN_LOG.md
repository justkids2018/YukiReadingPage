# Task 4 RUN LOG

## Commands

```bash
bash -n scripts/local_dev/*.sh
docker compose -f docker-compose.local.yml config
chmod +x scripts/local_dev/*.sh
./scripts/local_dev/status.sh
```

## Result

- `bash -n scripts/local_dev/*.sh` succeeded.
- `docker compose -f docker-compose.local.yml config` succeeded.
- Scripts were marked executable.
- `./scripts/local_dev/status.sh` executed but could not connect to the local Docker daemon:
  `Cannot connect to the Docker daemon at unix:///Users/qisd/.docker/run/docker.sock`

## Status

DONE_WITH_CONCERNS
