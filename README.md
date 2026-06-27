# Yuki Reading

Yuki Reading turns a photographed English reading page into an interactive learning flow for elementary school learners. The project is organized as three deployable parts:

- `yuki-web`: learner-facing H5 page for photo capture, OCR confirmation, and reading.
- `yuki-server`: Rust API for OCR, lesson generation, TTS, and PostgreSQL persistence.
- `yuki-admin`: internal admin page for reviewing OCR and generation tasks.

`yuki-server` follows a concise DDD + Clean Architecture layout: `core` contains entities, ports, and use cases; `adapters` contains HTTP, PostgreSQL, OCR, and LLM implementations; `framework` only wires dependencies and startup.

The original static prototype remains in `index.html` for reference while the MVP app is built out. Mobile app projects are not part of this repository.

## Project Docs

- Architecture: `docs/architecture.md`
- Engineering rules: `docs/engineering/README.md`
- API contracts: `docs/api/README.md`
- Development rules: `docs/engineering/development-rules.md`
- Documentation rules: `docs/engineering/documentation-rules.md`
- Deployment rules: `docs/engineering/deployment-system.md`
- Feature workflow: `doc/features/project-architecture/`
- Agent and development rules: `agent.md`
- Deployment compose files: `docker-compose.local.yml`, `docker-compose.prod.yml`

## Local Development

Start PostgreSQL locally:

```bash
docker compose -f docker-compose.local.yml up -d
```

Start the Rust API:

```bash
cd yuki-server
cp .env.example .env
cargo run
```

Start the H5 page:

```bash
cd yuki-web
npm install
npm run dev
```

Start the admin page:

```bash
cd yuki-admin
npm install
npm run dev
```

Production domain target: `yuki.keepthinking.me`.

## Deployment

Deployment is in scope for this project:

- Local deployment uses `docker-compose.local.yml` for PostgreSQL plus local dev servers.
- Server deployment uses `docker-compose.prod.yml`, nginx, static frontend assets, and the Rust API service.
- GitHub Actions workflows will cover CI validation and release/deploy automation.

Operational script entry points:

```bash
./scripts/local_dev/start.sh
./scripts/remote_service/status.sh
./scripts/deploy-release/step1-prepare.sh
./scripts/deploy-release/step2-deploy.sh
./scripts/git/commit-push.sh --push 'feat: describe change' -- <paths...>
```

Do not commit secrets. Use `.env.example`, GitHub Secrets, or server-side environment files for configuration.

## Static Prototype

Open `index.html` in a browser to inspect the original static prototype. No build step or server is required for that prototype only.

## Assets

- `assets/yuki-reading-logo-v2.png`: current header logo
- `assets/yuki-icon-concept.png`: Yuki mascot concept
