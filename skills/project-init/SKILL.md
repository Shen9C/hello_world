---
name: project-init
description: 项目初始化引导技能，通过结构化问答收集项目背景信息，自动配置项目环境
version: 1.0.0
author: AI Project Agent
tags: [initialization, setup, project-background, onboarding]
dependencies: ["bootstrap"]
triggers: ["初始化项目", "项目背景", "新建项目", "项目配置", "开始新项目"]
---

# 项目初始化引导（project-init）

## 使用场景

- 新项目启动，需要收集项目背景信息
- 已有项目需要补充结构化的项目描述
- 团队成员需要快速了解项目上下文

## 核心原则

1. **结构化收集**：通过预定义的信息模板，确保不遗漏关键信息
2. **渐进式引导**：分步骤提问，避免一次性给用户过多压力
3. **可选补充**：核心信息必填，扩展信息可选
4. **即时生效**：收集完成后立即更新项目配置文件

## 执行步骤

### Step 1: 信息收集

按以下顺序向用户提问，收集项目背景信息：

#### 必要信息（必须收集）

| 序号 | 信息项 | 说明 | 示例 |
|------|--------|------|------|
| 1 | **项目名称** | 项目的唯一标识 | `user-auth-service` |
| 2 | **项目描述** | 一句话说明项目做什么 | "提供用户认证和授权的微服务" |
| 3 | **技术栈** | 主要编程语言和框架 | Python + FastAPI, TypeScript + React |
| 4 | **项目目标** | 项目要解决的核心问题 | "实现安全的用户登录和权限管理" |
| 5 | **目标用户** | 谁会使用这个项目 | "内部开发者团队"、"终端用户" |

#### 扩展信息（可选收集）

| 序号 | 信息项 | 说明 | 示例 |
|------|--------|------|------|
| 6 | **团队规模** | 开发团队人数 | 3人、10人、 solo |
| 7 | **项目约束** | 时间/资源/技术限制 | "2周内完成 MVP"、"必须兼容 IE11" |
| 8 | **部署环境** | 目标部署平台 | Docker + K8s, Vercel, 本地服务器 |
| 9 | **质量要求** | 测试/安全/性能要求 | "90% 测试覆盖率"、"必须通过安全审计" |
| 10 | **已有代码** | 是否有现有代码基础 | "全新项目"、"基于 fork 的 xxx 项目" |

### Step 2: 信息确认

收集完成后，生成项目背景摘要并请用户确认：

```markdown
## 项目背景摘要

- **项目名称**: {name}
- **项目描述**: {description}
- **技术栈**: {tech_stack}
- **项目目标**: {goal}
- **目标用户**: {target_users}
- **团队规模**: {team_size}
- **项目约束**: {constraints}
- **部署环境**: {deployment}
- **质量要求**: {quality}
- **代码基础**: {codebase}

请确认以上信息是否正确，或需要修改？
```

### Step 3: 项目配置

用户确认后，自动执行以下配置：

#### 3.1 更新 pyproject.toml

```toml
[project]
name = "{name}"
description = "{description}"
```

#### 3.2 更新 README.md

在 README.md 顶部添加项目信息：

```markdown
# {name}

{description}

## 项目信息

- **技术栈**: {tech_stack}
- **目标用户**: {target_users}
- **部署环境**: {deployment}
```

#### 3.3 更新 CHANGELOG.md

在 `[Unreleased]` 下添加初始化记录：

```markdown
## [Unreleased]

### Added

- 项目初始化：{description}
- 技术栈：{tech_stack}
- 集成 Agent 协作协议（AGENTS.md）
- 集成 Skills 系统（SKILLS.md）
```

#### 3.4 创建项目配置文件

在 `specs/` 下创建 `PROJECT.md`，保存完整项目背景：

```markdown
# 项目背景

## 基本信息

- **项目名称**: {name}
- **创建时间**: {date}
- **版本**: 0.1.0

## 项目描述

{description}

## 技术栈

{tech_stack}

## 项目目标

{goal}

## 目标用户

{target_users}

## 约束条件

{constraints}

## 部署环境

{deployment}

## 质量要求

{quality}

## 代码基础

{codebase}
```

#### 3.5 配置质量门禁

根据技术栈自动更新 `AGENTS.md` 第 3.1 节的基础门禁：

| 技术栈关键词 | 代码检查 | 测试运行 |
|-------------|---------|---------|
| Python | `ruff check .` | `pytest` |
| TypeScript / JavaScript | `eslint .` | `npm test` |
| Rust | `cargo clippy` | `cargo test` |
| Go | `golangci-lint run` | `go test ./...` |
| Java | `mvn checkstyle:check` | `mvn test` |

### Step 4: 完成反馈

配置完成后，输出初始化结果：

```markdown
## 项目初始化完成

✅ 项目配置已更新：pyproject.toml, README.md
✅ 项目背景已记录：specs/PROJECT.md
✅ 质量门禁已配置：AGENTS.md
✅ 变更记录已更新：CHANGELOG.md

### 下一步

1. 确认 `skills/` 目录中的 Skill 是否满足项目需求
2. 如需新增 Skill，请参考 SKILLS.md 中的规范
3. 开始开发："新增 xxx 功能"
```

## 验收清单

- [ ] 必要信息（5 项）已全部收集
- [ ] 用户已确认项目背景摘要
- [ ] pyproject.toml 已更新
- [ ] README.md 已添加项目信息
- [ ] CHANGELOG.md 已添加初始化记录
- [ ] specs/PROJECT.md 已创建
- [ ] AGENTS.md 质量门禁已配置
- [ ] 完成反馈已输出

## 质量门禁

- 信息收集完整性：5 项必要信息全部收集
- 用户确认：项目背景摘要必须经过用户确认
- 配置更新：所有配置文件必须实际更新（非仅输出）

## 变更记录

### 1.0.0 (2026-07-10)
- 初始版本
- 定义项目背景信息模板（5 项必要 + 5 项扩展）
- 实现渐进式引导流程
- 自动配置项目文件
