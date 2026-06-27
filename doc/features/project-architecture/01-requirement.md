# 项目架构整理需求

## 功能名称

借鉴 `kiki_chain` 整理 Yuki Reading 项目架构

## 背景与动机

- **解决什么问题**：当前项目处于从静态原型拆分为 Web、Admin、Server 与部署体系的阶段，需要参考成熟项目 `kiki_chain` 的组织方式，形成清晰、可维护、可发布的工程结构。
- **当前痛点**：项目已有 `yuki-web`、`yuki-admin`、`yuki-server`、Docker 配置和文档雏形，但架构边界、部署入口、GitHub workflow 与文档说明还需要统一整理。
- **不做会怎样**：后续功能开发、环境搭建、自动化构建和发布容易出现重复配置、边界混乱、维护成本升高。

## 用户故事

- US-1: 作为项目维护者，我希望参考 `kiki_chain` 的项目组织方式整理 Yuki Reading，以便后续开发和部署路径清晰。
- US-2: 作为开发者，我希望项目明确只保留 Web/Admin/Server 方向，不引入移动端，以便减少无关工程复杂度。
- US-3: 作为发布负责人，我希望保留并整理本地部署和服务器部署链路，尤其是 GitHub Actions workflow，以便后续可以稳定构建、发布和上线。

## 子需求点

| ID | 子需求 | 状态 | 备注 |
|----|--------|------|------|
| R-1 | 分析 `kiki_chain` 的目录结构、部署配置、GitHub workflow 与文档组织 | 已澄清 | 作为参考对象，不做简单复制 |
| R-2 | 整理 Yuki Reading 当前项目架构 | 已澄清 | 保留 `yuki-web`、`yuki-admin`、`yuki-server` 的主体方向 |
| R-3 | 不规划、不新增移动端工程 | 已澄清 | 明确排除 Android/iOS/Flutter/React Native 等移动端 |
| R-4 | 保留并整理部署相关内容 | 已澄清 | 包含本地部署和服务器部署 |
| R-5 | 重点整理 GitHub Actions workflow | 已澄清 | 用户强调“尤其 github workflow” |
| R-6 | 更新项目文档，使本地开发、架构边界、部署入口可读 | 已澄清 | 预计更新 README/agent/doc，待分析后确定具体文件 |
| R-7 | 整理项目开发规则 | 已澄清 | 用户确认补充“项目架构 还有开发规则” |
| R-8 | 整理项目文档规则 | 已澄清 | 用户补充“文档规则”，需明确文档目录、命名、更新时机和内容边界 |

## 验收标准

- AC-1: Given 当前仓库和 `kiki_chain` 均可访问，When 完成分析，Then 产出 `doc/features/project-architecture/02-analysis.md`，列出可借鉴项、不可采用项和当前项目差异。
- AC-2: Given 项目架构整理完成，When 查看仓库根目录，Then Web/Admin/Server/部署/workflow 的职责边界清晰，不包含新增移动端工程。
- AC-3: Given GitHub Actions workflow 被整理，When 查看 `.github/workflows`，Then 能识别构建、镜像/发布或部署相关流程的用途、触发条件和必要 secrets。
- AC-4: Given 文档更新完成，When 新开发者阅读 README 或相关 doc，Then 能理解本地开发、本地部署、服务器部署、服务组成、部署入口和不支持移动端的边界。
- AC-5: Given 代码或配置发生调整，When 执行对应验证命令，Then 至少完成静态检查、构建或配置语法层面的验证，并记录结果。
- AC-6: Given 开发规则整理完成，When 查看项目规则文档，Then 能明确后端、前端、部署、配置、测试与提交边界。
- AC-7: Given 文档规则整理完成，When 新增需求、设计、部署或运行记录，Then 能按统一目录和模板落盘，并知道哪些文档必须随代码同步更新。

## 边界 / 不在范围内

- 不新增 Android、iOS、Flutter、React Native 或其他移动端工程。
- 不把 `kiki_chain` 的业务逻辑直接迁移到 Yuki Reading。
- 不在未确认前执行真实服务器部署。
- 不在未确认前推送分支、创建 PR 或修改远端环境。

## 数据需求

- 新增字段 / 表：无预期。
- 修改字段 / 表：无预期。
- 数据迁移需要：否。

## 非功能需求

- **可维护性**：目录、文档、workflow 命名应直观，职责边界清楚。
- **安全**：workflow 中不得提交真实密钥；部署 secrets 仅通过 GitHub Secrets 或环境变量引用。
- **兼容性**：优先保持现有 `yuki-web`、`yuki-admin`、`yuki-server` 的开发方式可用。
- **可观测**：本地部署、服务器部署和发布流程应保留足够日志输出，便于定位失败。

## 风险与未知

- 风险 1：`kiki_chain` 的部署方式可能包含本项目暂不需要的移动端或复杂生产链路，需要筛选后借鉴。
- 风险 2：当前仓库已有大量未提交文件，整理架构时需避免误删或覆盖已有工作。
- 未知 1：服务器部署目标是仅生成镜像并手动拉取，还是 GitHub Actions 自动登录服务器完成部署，需要在 workflow 设计阶段确认。
- 未知 2：GitHub Secrets、镜像仓库、服务器访问方式是否已经配置，需要分析后确认。

## 关联

- 参考项目：`/Users/qisd/Documents/development/my_project/kiki_chain`
- 当前项目：`/Users/qisd/Documents/development/my_project/YukiReadingPage`
- 当前分支：`first_mvp`

## 对齐确认

- [ ] 用户已确认所有子需求点
- [ ] 用户已确认验收标准
- [ ] 用户已确认 Out of Scope

用户已于 2026-06-26 回复 `/confirm`，并补充本轮需包含“项目架构”“开发规则”和“文档规则”。
