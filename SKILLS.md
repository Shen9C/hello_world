# SKILLS

本文件定义项目可复用的开发技能（Skills），遵循 Anthropic Skills 标准。

## Skills 目录结构

```
skills/
├── bootstrap/              # 项目初始化技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── incremental-feature/    # 增量需求开发技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── bugfix/                 # 缺陷修复技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── review/                 # 代码审查技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── ci-cd-pipeline/         # CI/CD 流水线技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── continuous-verification/ # 持续验证技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── security-policy/        # 安全策略技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── subagent-orchestration/ # 子 Agent 编排技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
├── business-process/       # 业务流程编排技能
│   ├── SKILL.md
│   ├── scripts/
│   ├── references/
│   └── assets/
└── impact-analysis/        # 全维度影响分析技能
    ├── SKILL.md
    ├── scripts/
    ├── references/
    └── assets/
```

## SKILL.md 标准格式

每个 Skill 必须包含一个 `SKILL.md` 文件，由 YAML frontmatter 和 Markdown 正文组成。

### 最小示例

```yaml
---
name: template-skill
description: Replace with description of the skill and when Claude should use it.
---
# Insert instructions below
```

### 完整示例

```yaml
---
name: bootstrap
description: 项目初始化技能，用于新仓库启动或需要统一目录结构、依赖管理、质量检查的场景
version: 1.0.0
author: AI Project Agent
tags: [initialization, setup, project-structure]
dependencies: []
---

# 项目初始化（bootstrap）

## 使用场景

- 新仓库启动
- 需要统一目录结构、依赖管理、质量检查

## 执行步骤

1. 创建基础目录：`src/`、`tests/`、`docs/`、`specs/`、`scripts/`。
2. 初始化 `pyproject.toml` 与开发依赖。
3. 配置 `ruff`、`pytest`。
4. 建立 `README.md`、`CHANGELOG.md`。
5. 添加最小可运行示例代码与单元测试。

## 验收清单

- [ ] `python -m ai_project_agent` 可执行
- [ ] `pytest` 通过
- [ ] `ruff check .` 通过

## 质量门禁

- 代码风格检查：`ruff check .`
- 单元测试：`pytest`
- 类型检查：`mypy`（如适用）

## 变更记录

### 1.0.0 (2026-04-03)
- 初始版本
```

## YAML Frontmatter 字段说明

### 必需字段

- `name`: 技能名称，用于标识和引用
- `description`: 技能描述，说明技能的作用和使用场景

### 可选字段

- `version`: 技能版本号（语义化版本）
- `author`: 技能作者
- `tags`: 技能标签数组，用于分类和搜索
- `dependencies`: 依赖的其他技能或工具
- `triggers`: 触发技能的关键词或模式
- `examples`: 使用示例

## Skills 开发最佳实践

### 1. 技能发现

- 使用清晰的 `name` 和 `description` 使技能易于发现
- 通过 `tags` 提供多个分类维度
- 在 `triggers` 中定义常见触发模式

### 2. 技能设计

- 保持技能专注，每个技能解决一个明确的问题
- 将复杂技能拆分为多个子技能
- 使用 `scripts/` 目录存放可执行代码
- 使用 `references/` 目录存放参考资料

### 3. 技能文档

- 提供清晰的使用场景和触发条件
- 详细说明执行步骤和验收标准
- 包含示例和常见问题解答
- 记录变更历史和版本信息

### 4. 技能测试

- 为每个技能定义验收清单
- 包含自动化测试脚本
- 提供手动测试步骤
- 记录已知问题和限制

### 5. 技能维护

- 使用语义化版本号
- 记录每次变更的详细信息
- 定期审查和更新技能
- 收集用户反馈并持续改进

## 项目现有 Skills

### Skill A: 项目初始化（bootstrap）

**位置**: `skills/bootstrap/SKILL.md`

**触发词汇**: 新项目、初始化、bootstrap、setup

**触发场景**:
- 新仓库启动
- 需要统一目录结构、依赖管理、质量检查

**执行步骤**:
1. 创建基础目录：`src/`、`tests/`、`docs/`、`specs/`、`scripts/`。
2. 初始化 `pyproject.toml` 与开发依赖。
3. 配置 `ruff`、`pytest`。
4. 建立 `README.md`、`CHANGELOG.md`。
5. 添加最小可运行示例代码与单元测试。

**验收清单**:
- [ ] `python -m ai_project_agent` 可执行
- [ ] `pytest` 通过
- [ ] `ruff check .` 通过

### Skill A1: 项目初始化引导（project-init）

**位置**: `skills/project-init/SKILL.md`

**触发词汇**: 初始化项目、项目背景、新建项目、项目配置、开始新项目

**依赖技能**: `bootstrap`

**触发场景**:
- 新项目启动，需要收集项目背景信息
- 已有项目需要补充结构化的项目描述
- 团队成员需要快速了解项目上下文

**执行步骤**:
1. 按模板收集 5 项必要信息（项目名称、描述、技术栈、目标、用户）和 5 项扩展信息
2. 生成项目背景摘要，请用户确认
3. 自动更新 pyproject.toml、README.md、CHANGELOG.md
4. 创建 specs/PROJECT.md 保存完整项目背景
5. 根据技术栈配置 AGENTS.md 质量门禁

**验收清单**:
- [ ] 5 项必要信息已全部收集
- [ ] 用户已确认项目背景摘要
- [ ] pyproject.toml 已更新
- [ ] specs/PROJECT.md 已创建
- [ ] AGENTS.md 质量门禁已配置

### Skill B: 增量需求开发（incremental-feature）

**位置**: `skills/incremental-feature/SKILL.md`

**触发词汇**: 新功能、功能开发、增量开发、feature

**依赖技能**: 无（可根据项目需要配置）

**触发场景**:
- 新增功能
- 现有行为修改

**执行步骤**:
1. 在 `specs/` 创建功能规格文件。
2. 明确验收标准（至少 2 条）。
3. 小步实现（优先保证向后兼容）。
4. 增补单元测试与必要文档。
5. 更新 `CHANGELOG.md`。

**验收清单**:
- [ ] 规格中的验收标准均有实现证据
- [ ] 新增测试覆盖关键路径
- [ ] 不破坏已有公开接口（或在文档中明确破坏性变更）

### Skill C: 缺陷修复（bugfix）

**位置**: `skills/bugfix/SKILL.md`

**触发词汇**: 修复、bugfix、缺陷、问题

**执行步骤**:
1. 先编写失败测试复现问题。
2. 最小改动修复。
3. 回归相关测试。
4. 在变更记录中标记 `Fixed`。

**验收清单**:
- [ ] 失败测试已通过
- [ ] 回归测试无失败
- [ ] 变更记录已更新

### Skill D: 代码审查（review）

**位置**: `skills/review/SKILL.md`

**触发词汇**: 审查、review、代码检查、质量检查

**审查优先级**:
1. 功能正确性与边界条件
2. 回归风险
3. 可维护性
4. 性能与安全
5. 风格一致性

**验收清单**:
- [ ] 功能正确性验证通过
- [ ] 回归风险评估完成
- [ ] 代码质量标准符合要求
- [ ] 文档更新完整

### Skill E: CI/CD 流水线（ci-cd-pipeline）

**位置**: `skills/ci-cd-pipeline/SKILL.md`

**触发词汇**: CI/CD、流水线、自动化部署、持续集成

**触发场景**:
- 需要自动化构建和测试流程
- 需要支持多环境部署
- 需要实现持续集成和持续部署

**执行步骤**:
1. 流水线设计：定义阶段、配置环境变量、设置触发条件
2. 构建阶段：安装依赖、代码编译、生成构建产物
3. 测试阶段：运行单元测试、集成测试、安全扫描
4. 质量检查：代码风格检查、类型检查、依赖安全检查
5. 部署阶段：部署到开发/测试/预发布/生产环境
6. 验证和监控：部署后验证、性能监控、错误追踪

**验收清单**:
- [ ] 流水线配置完整
- [ ] 所有阶段正常执行
- [ ] 测试覆盖率达标
- [ ] 安全扫描通过
- [ ] 部署成功且无回滚

### Skill F: 持续验证（continuous-verification）

**位置**: `skills/continuous-verification/SKILL.md`

**触发词汇**: 持续验证、部署验证、监控、健康检查

**触发场景**:
- 部署后需要验证系统状态
- 需要持续监控应用健康度
- 需要自动检测和响应问题

**执行步骤**:
1. 预部署检查：验证配置、检查依赖服务状态
2. 部署时验证：监控部署进度、检查服务启动状态
3. 部署后验证：运行冒烟测试、检查日志错误、验证关键指标
4. 持续验证：监控错误率、响应时间、业务指标
5. 问题响应：自动检测异常、触发告警、执行回滚

**验收清单**:
- [ ] 健康检查配置完成
- [ ] 冒烟测试通过
- [ ] 性能指标正常
- [ ] 告警配置完成
- [ ] 回滚机制测试通过

### Skill G: 安全策略（security-policy）

**位置**: `skills/security-policy/SKILL.md`

**触发词汇**: 安全策略、安全检查、合规、访问控制

**触发场景**:
- 需要定义项目安全策略
- 需要执行自动化安全检查
- 需要确保合规性

**执行步骤**:
1. 安全策略定义：代码安全标准、依赖安全要求、访问控制策略
2. 安全工具配置：代码安全扫描、依赖安全检查、密钥管理
3. 自动化安全检查：集成到 CI/CD、每次提交执行、定期全面扫描
4. 安全监控：监控安全事件、异常行为、生成安全报告
5. 安全响应：定义响应流程、配置自动响应、建立应急响应团队

**验收清单**:
- [ ] 无硬编码密钥
- [ ] 无已知漏洞
- [ ] 访问控制配置正确
- [ ] 敏感数据加密
- [ ] 安全扫描通过

### Skill H: 子 Agent 编排（subagent-orchestration）

**位置**: `skills/subagent-orchestration/SKILL.md`

**触发词汇**: 子 Agent、编排、协作、分解任务

**触发场景**:
- 需要处理复杂的多步骤任务
- 需要隔离不同任务的上下文
- 需要并行执行独立任务

**执行步骤**:
1. 任务分解：分析任务复杂度、识别并行子任务、定义输入输出
2. Agent 分配：根据任务类型选择 Agent、配置权限和资源限制
3. 上下文准备：为每个 Agent 准备上下文、限制文件系统操作
4. 任务执行：并行执行子任务、监控进度、处理错误
5. 结果聚合：收集结果、验证正确性、整合生成最终输出

**验收清单**:
- [ ] 任务分解合理且完整
- [ ] Agent 分配正确且职责清晰
- [ ] 上下文隔离有效
- [ ] 安全控制到位
- [ ] 结果聚合正确

### Skill I: 业务流程编排（business-process）

**位置**: `skills/business-process/SKILL.md`

**触发词汇**: 业务流程、工作流、流程编排、业务处理

**依赖技能**: 无（可根据项目需要配置）

**触发场景**:
- 需要定义和管理复杂的业务流程
- 需要自动化执行多步骤业务任务
- 需要实现状态驱动的业务流转
- 需要支持并行处理和分支逻辑

**执行步骤**:
1. 流程分析：识别业务流程的起点和终点，梳理关键节点
2. 流程建模：使用状态机或流程图描述流程
3. 任务定义：将流程节点映射为具体任务
4. 流程编排：定义任务间的执行顺序和依赖关系
5. 流程实现：编写流程执行引擎和状态持久化
6. 流程测试：验证流程逻辑和异常处理
7. 流程部署：部署流程执行引擎并配置监控

**验收清单**:
- [ ] 流程定义完整且可执行
- [ ] 状态转换逻辑正确
- [ ] 并行分支执行正常
- [ ] 异常处理流程覆盖
- [ ] 流程测试用例通过

### Skill J: 全维度影响分析（impact-analysis）

**位置**: `skills/impact-analysis/SKILL.md`

**触发词汇**: 影响分析、全维度评估、适配检查、风险评估

**依赖技能**: 无

**触发场景**:
- 新增业务需求分析完成后，需要评估对系统各维度的影响
- 修改现有功能前，需要识别可能受影响的模块
- 业务流程变更时，需要检查所有相关组件的适配情况
- 任何变更前的风险评估和影响范围确认

**执行步骤**:
1. 准备阶段：收集需求文档、确认变更范围、确定参与角色
2. 维度扫描：使用影响维度清单逐项检查，标记适配需求
3. 风险评估：对每个影响进行风险分级，确定优先级和应对策略
4. 影响汇总：汇总分析结果，生成影响分析报告
5. 决策确认：与相关角色确认分析结果，确定最终适配方案

**影响维度**:
- 数据模型、API 接口、安全策略、性能、CI/CD、监控、文档、业务流程、配置、向后兼容

**验收清单**:
- [ ] 所有维度均已检查并记录
- [ ] 风险评估完整且有应对策略
- [ ] 适配任务清单已生成
- [ ] 影响分析报告已确认
- [ ] 相关角色已参与评估

## Skills 工作流编排

### 顺序工作流

适用于需要按特定顺序执行多步骤流程的场景：

```markdown
## 工作流：新功能开发

### 步骤 1：需求分析
- 阅读 `specs/` 中的需求文档
- 识别所需的 Skills
- 制定实施计划

### 步骤 2：实现
- 加载 `incremental-feature` Skill
- 按照执行步骤实现功能
- 编写测试

### 步骤 3：审查
- 加载 `review` Skill
- 执行代码审查
- 修复发现的问题

### 步骤 4：发布
- 更新 `CHANGELOG.md`
- 更新相关文档
- 准备发布
```

### 并行工作流

适用于可以并行执行的任务：

```markdown
## 工作流：多技能并行执行

### 并行任务 1：代码实现
- 加载 `incremental-feature` Skill
- 实现核心功能

### 并行任务 2：测试开发
- 加载 `test-development` Skill
- 编写测试用例

### 汇聚点：集成验证
- 运行所有测试
- 验证功能完整性
```

## Skills 版本管理

### 语义化版本

使用语义化版本号：`MAJOR.MINOR.PATCH`

- `MAJOR`: 不兼容的 API 变更
- `MINOR`: 向后兼容的功能新增
- `PATCH`: 向后兼容的问题修复

### 变更记录

在 `SKILL.md` 中记录变更历史：

```markdown
## 变更记录

### 2.0.0 (2026-04-03)
- 重构执行步骤
- 新增自动化测试脚本
- 破坏性变更：修改了验收标准格式

### 1.1.0 (2026-03-15)
- 新增示例代码
- 改进文档说明

### 1.0.0 (2026-02-01)
- 初始版本
```

## Skills 质量保证

### 技能验证

- 每个 Skill 必须定义验收清单
- 验收清单必须可自动化执行
- 定期运行技能验证测试

### 技能审查

- 新增或修改 Skill 必须经过审查
- 审查重点关注：正确性、完整性、可维护性
- 审查通过后才能合并到主分支

### 技能监控

- 监控 Skills 的使用频率和成功率
- 收集用户反馈
- 持续优化和改进

## 参考资源

- [Anthropic Skills 官方文档](https://www.anthropic.com/engineering/equipping-agents-for-the-real-world-with-agent-skills)
- [Skills 开发完整指南](https://resources.anthropic.com/hubfs/The-Complete-Guide-to-Building-Skill-for-Claude.pdf)
- [Anthropic Skills GitHub 仓库](https://github.com/anthropics/skills)