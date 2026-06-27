# Yuki Reading Agent Rules

## Rule Entry

Start from this file before changing architecture, backend code, frontend code, deployment, workflows, or docs. Keep this entry short; detailed long-form rules live in `docs/engineering/`.

Current scope:

- Build and maintain `yuki-web`, `yuki-admin`, and `yuki-server`.
- Keep local deployment, server deployment, and GitHub workflow automation in scope.
- Do not add Android, iOS, Flutter, React Native, or other mobile app projects.

Read `docs/engineering/README.md` before changing project structure, API contracts, documentation rules, local deployment, server deployment, CI, or Agent rules.

## Architecture

- Use concise DDD + Clean Architecture for backend work.
- Keep domain rules in `yuki-server/src/core`.
- Keep framework startup and dependency wiring in `yuki-server/src/framework`.
- Keep external integrations in `yuki-server/src/adapters`.
- Keep `main.rs` thin; it should only load config, build the app, and start the server.

## Feature Organization

- Put each feature in its own focused directory whenever practical.
- A feature directory should contain the files that change together.
- Do not mix unrelated feature logic into shared modules for convenience.
- Add shared code only when at least two features need the same behavior.

## Current Feature Boundaries

- Learning task domain: `yuki-server/src/core/entities`, `yuki-server/src/core/ports`, `yuki-server/src/core/use_cases`.
- HTTP API: `yuki-server/src/adapters/http`.
- Persistence: `yuki-server/src/adapters/persistence`.
- Provider integrations: `yuki-server/src/adapters/providers`.
- Learner H5 page: `yuki-web/src`.
- Internal admin page: `yuki-admin/src`.

## Development Rules

- API handlers should call use cases, not cloud providers or persistence implementations directly.
- Frontend projects should stay independent: learner-facing code belongs in `yuki-web`, internal review tools belong in `yuki-admin`.
- Prefer small feature directories and explicit modules over broad shared abstractions.
- Add shared code only when at least two features need the same behavior.
- Keep generated assets, build output, dependency directories, local runtime files, and secrets out of git.

## Documentation Rules

- Follow `docs/engineering/documentation-rules.md`.
- Project-level docs belong in `docs/`.
- Feature workflow records can live in `doc/features/<feature>/`.
- API contracts live under `docs/api/`.
- Architecture, engineering rules, deployment notes, and workflow behavior must be updated with related code or config changes.
- README stays as an entry point; detailed rules belong in docs.

## Deployment Rules

- Follow `docs/engineering/deployment-system.md`.
- Local deployment and server deployment are both part of the project.
- GitHub Actions should orchestrate validation, build, image publishing, and deploy entry points.
- Deployment logic should live in scripts or compose files, not only inside workflow YAML.
- Do not commit real secrets, certificates, or private keys.
- Do not run destructive deployment commands such as deleting volumes or production directories without explicit confirmation.

## Implementation Style

- Prefer simple, explicit modules over broad abstractions.
- Keep provider boundaries replaceable: OCR, LLM, and TTS must stay behind ports/adapters.
- Do not call Tencent Cloud, DeepSeek, or TTS providers directly from HTTP handlers.
- Keep generated assets, build output, and local runtime files out of git.
