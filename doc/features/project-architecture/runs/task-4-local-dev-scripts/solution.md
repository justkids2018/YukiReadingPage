# Task 4 Solution

## Summary

Added a minimal local script set for Yuki Reading:

- `start.sh` starts PostgreSQL and prints the backend/web/admin commands to run in separate terminals.
- `stop.sh` stops local compose services without deleting volumes.
- `status.sh` shows docker compose service status and key local ports.
- `logs.sh` shows PostgreSQL docker logs or local redirected app logs.

The scripts are intentionally lightweight and aligned with the current repository shape.

## Notes

- `start.sh` requires `yuki-server/.env` to exist before backend startup.
- `logs.sh` expects redirected logs under `${TMPDIR:-/tmp}/yuki-reading/` for backend/web/admin.
