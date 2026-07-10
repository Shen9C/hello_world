---
name: ci-cd-pipeline
description: CI/CD 流水线技能，用于实现自动化构建、测试、部署流程，支持多环境管理和持续集成
version: 1.0.0
author: AI Project Agent
tags: [ci-cd, pipeline, automation, deployment, harness-engineering]
dependencies: []
triggers: ["CI/CD", "流水线", "自动化部署", "持续集成"]
---

# CI/CD 流水线（ci-cd-pipeline）

## 使用场景

- 需要自动化构建和测试流程
- 需要支持多环境部署
- 需要实现持续集成和持续部署
- 需要标准化发布流程

## 核心原则

### 1. Git 作为单一事实来源
- 所有流水线配置存储在 Git 中
- 主分支代表官方发布线
- 禁止直接推送到主分支

### 2. 模板化标准化
- 使用标准化流水线模板
- 集中团队创建"黄金"模板
- 通过 OPA 策略强制执行规则

### 3. 自动化验证
- 每次提交自动触发流水线
- 自动化测试和代码检查
- 自动化部署到测试环境

### 4. 持续反馈
- 快速反馈构建和测试结果
- 实时显示流水线状态
- 自动通知相关人员

## 执行步骤

1. **流水线设计**
   - 定义流水线阶段（构建、测试、部署）
   - 配置环境变量和密钥
   - 设置触发条件（push、PR、schedule）

2. **构建阶段**
   - 安装依赖
   - 代码编译/打包
   - 生成构建产物
   - 缓存依赖和构建结果

3. **测试阶段**
   - 运行单元测试
   - 运行集成测试
   - 代码覆盖率检查
   - 安全扫描

4. **质量检查**
   - 代码风格检查（ruff）
   - 类型检查（mypy）
   - 依赖安全检查
   - 许可证合规检查

5. **部署阶段**
   - 部署到开发环境
   - 运行冒烟测试
   - 部署到预发布环境
   - 执行端到端测试
   - 部署到生产环境（需审批）

6. **验证和监控**
   - 部署后验证
   - 性能监控
   - 错误追踪
   - 自动回滚（如需要）

## 流水线模板

### 基础流水线

```yaml
name: CI/CD Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main]

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.10'
      - name: Install dependencies
        run: |
          pip install -e .[dev]
      - name: Run tests
        run: pytest
      - name: Run linter
        run: ruff check .

  deploy:
    needs: build
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - name: Deploy to production
        run: echo "Deploying to production"
```

### 高级流水线（带 Test Intelligence）

```yaml
name: Advanced CI/CD Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main]

jobs:
  test-intelligence:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Analyze changes
        id: changes
        run: |
          # 分析变更的文件
          # 确定需要运行的测试
          echo "affected_tests=tests/test_changed_module.py" >> $GITHUB_OUTPUT
      - name: Run affected tests
        run: pytest ${{ steps.changes.outputs.affected_tests }}

  security-scan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Run security scan
        run: |
          pip install bandit safety
          bandit -r src/
          safety check

  deploy:
    needs: [test-intelligence, security-scan]
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    environment: production
    steps:
      - name: Deploy
        run: echo "Deploying to production"
      - name: Continuous verification
        run: echo "Running post-deployment checks"
```

## 环境管理

### 环境配置
- **开发环境**：每次提交自动部署
- **测试环境**：PR 合并后自动部署
- **预发布环境**：需要手动触发
- **生产环境**：需要审批和手动触发

### 环境变量
- 使用 GitHub Secrets 存储敏感信息
- 不同环境使用不同的变量集
- 定期轮换密钥

## OPA 策略示例

```rego
package pipeline

default allow = false

allow {
  input.pipeline.type == "build"
  input.pipeline.image == "python:3.10"
}

allow {
  input.pipeline.type == "deploy"
  input.pipeline.environment == "production"
  input.pipeline.approved == true
}

deny[msg] {
  input.pipeline.type == "deploy"
  input.pipeline.environment == "production"
  not input.pipeline.security_scan_passed
  msg := "Deployment to production requires security scan"
}
```

## 验收清单

- [ ] 流水线配置完整
- [ ] 所有阶段正常执行
- [ ] 测试覆盖率达标
- [ ] 安全扫描通过
- [ ] 部署成功且无回滚
- [ ] 监控和告警配置完成

## 质量门禁

- 所有测试必须通过
- 代码覆盖率 > 80%
- 安全扫描无高危漏洞
- 部署成功率 > 99%
- 部署时间 < 10 分钟

## Harness Engineering 最佳实践

- ✅ 使用模板标准化流水线
- ✅ 启用 Test Intelligence（智能测试选择）
- ✅ 在部署后配置持续验证
- ✅ 用 OPA 策略自动执行安全检查
- ✅ 配置合理的冻结窗口
- ✅ Git 作为单一事实来源
- ✅ 实现自动化审批流程

## 禁止事项

- ❌ 在生产环境直接滚动更新没有验证
- ❌ 忽略测试环境/预发布环境的资源浪费
- ❌ 把所有环境都配置成相同
- ❌ 跳过安全检查直接部署
- ❌ 在冻结窗口期间部署

## 变更记录

### 1.0.0 (2026-04-03)
- 初始版本
- 实现基础 CI/CD 流水线
- 集成 Test Intelligence
- 添加 OPA 策略支持