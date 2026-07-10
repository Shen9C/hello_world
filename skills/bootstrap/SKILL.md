---
name: bootstrap
description: 项目初始化技能，用于新仓库启动或需要统一目录结构、依赖管理、质量检查的场景
version: 1.0.0
author: AI Project Agent
tags: [initialization, setup, project-structure, harness-engineering]
dependencies: []
triggers: ["新项目", "初始化", "bootstrap", "setup"]
---

# 项目初始化（bootstrap）

## 使用场景

- 新仓库启动
- 需要统一目录结构、依赖管理、质量检查
- 应用 harness engineering 最佳实践

## 执行步骤

1. **创建基础目录结构**
   - 创建 `src/`、`tests/`、`docs/`、`specs/`、`scripts/`、`skills/` 目录
   - 创建 `skills/` 下的各个技能目录
   - 创建 `.github/workflows/` 用于 CI/CD 配置

2. **初始化项目配置**
   - 初始化 `pyproject.toml` 与开发依赖
   - 配置 `ruff`、`pytest`、`mypy`
   - 添加 pre-commit 配置

3. **建立文档体系**
   - 建立 `README.md`、`CHANGELOG.md`
   - 创建 `AGENTS.md` 定义 Agent 协作协议
   - 创建 `SKILLS.md` 定义可复用技能

4. **配置安全策略**
   - 创建 `.gitignore` 文件
   - 配置代码安全扫描工具
   - 设置依赖安全检查

5. **设置 CI/CD 基础**
   - 创建 GitHub Actions 工作流
   - 配置自动化测试和代码检查
   - 设置自动化部署流程

6. **添加最小可运行示例**
   - 创建最小可运行示例代码
   - 编写单元测试
   - 添加使用文档

## 验收清单

- [ ] 基础目录结构完整
- [ ] `python -m ai_project_agent` 可执行
- [ ] `pytest` 通过
- [ ] `ruff check .` 通过
- [ ] CI/CD 流水线配置完成
- [ ] 安全策略配置完成
- [ ] 文档完整且清晰

## 质量门禁

- 代码风格检查：`ruff check .`
- 单元测试：`pytest`
- 类型检查：`mypy`（如适用）
- 安全扫描：`bandit` 或 `safety`
- 依赖检查：`pip-audit`

## Harness Engineering 最佳实践

- ✅ 使用模板标准化项目结构
- ✅ 启用 Test Intelligence（智能测试选择）
- ✅ 配置自动化安全检查
- ✅ 设置合理的冻结窗口
- ✅ 实现持续验证机制

## 变更记录

### 1.0.0 (2026-04-03)
- 初始版本
- 集成 harness engineering 最佳实践