---
name: security-policy
description: 安全策略技能，用于定义和执行项目安全策略，包括代码安全、依赖安全、访问控制等
version: 1.0.0
author: AI Project Agent
tags: [security, policy, compliance, harness-engineering]
dependencies: []
triggers: ["安全策略", "安全检查", "合规", "访问控制"]
---

# 安全策略（security-policy）

## 使用场景

- 需要定义项目安全策略
- 需要执行自动化安全检查
- 需要确保合规性
- 需要控制访问权限

## 核心原则

### 1. 安全左移
- 在开发早期就考虑安全
- 自动化安全检查
- 安全作为质量门禁

### 2. 最小权限原则
- 只授予必要的权限
- 定期审查权限
- 及时撤销不必要的权限

### 3. 深度防御
- 多层安全防护
- 不依赖单一安全措施
- 假设会被攻破

### 4. 持续监控
- 实时监控安全事件
- 定期安全审计
- 持续改进安全措施

## 执行步骤

1. **安全策略定义**
   - 定义代码安全标准
   - 定义依赖安全要求
   - 定义访问控制策略
   - 定义数据保护策略

2. **安全工具配置**
   - 配置代码安全扫描工具
   - 配置依赖安全检查工具
   - 配置密钥管理工具
   - 配置访问控制工具

3. **自动化安全检查**
   - 集成到 CI/CD 流水线
   - 在每次提交时执行
   - 在部署前执行
   - 定期执行全面扫描

4. **安全监控**
   - 监控安全事件
   - 监控异常行为
   - 监控合规性
   - 生成安全报告

5. **安全响应**
   - 定义安全事件响应流程
   - 配置自动响应机制
   - 建立应急响应团队
   - 定期演练

## 安全策略领域

### 代码安全
- **静态代码分析**：使用 bandit、semgrep 等工具
- **依赖安全**：使用 safety、pip-audit 等工具
- **密钥管理**：不将密钥提交到代码库
- **输入验证**：验证所有用户输入
- **输出编码**：编码所有输出

### 依赖安全
- **依赖扫描**：定期扫描依赖漏洞
- **依赖更新**：及时更新有漏洞的依赖
- **依赖锁定**：使用依赖锁定文件
- **供应链安全**：验证依赖的完整性

### 访问控制
- **认证**：强认证机制
- **授权**：基于角色的访问控制
- **审计**：记录所有访问
- **最小权限**：只授予必要权限

### 数据保护
- **加密**：加密敏感数据
- **备份**：定期备份数据
- **隐私**：遵守隐私法规
- **保留**：定义数据保留策略

## 安全工具

### 静态代码分析
```bash
# Bandit - Python 安全扫描
bandit -r src/

# Semgrep - 通用安全扫描
semgrep --config=auto src/

# Snyk - 依赖和代码安全
snyk test
```

### 依赖安全
```bash
# Safety - Python 依赖安全
safety check

# pip-audit - 依赖漏洞检查
pip-audit

# Snyk - 依赖安全
snyk monitor
```

### 密钥管理
```bash
# 使用环境变量
export API_KEY="your-api-key"

# 使用密钥管理服务
# AWS Secrets Manager
# Azure Key Vault
# Google Secret Manager
```

## 安全策略配置

### OPA 策略示例

```rego
package security

# 禁止将密钥提交到代码库
deny[msg] {
  input.files[file].content contains "password"
  msg := "File contains password"
}

deny[msg] {
  input.files[file].content contains "api_key"
  msg := "File contains API key"
}

# 要求所有 Python 文件通过安全扫描
deny[msg] {
  input.files[file].path endswith ".py"
  not input.security_scan[file]
  msg := "File has not been security scanned"
}

# 要求所有依赖通过安全检查
deny[msg] {
  not input.dependency_check_passed
  msg := "Dependencies have not been security checked"
}
```

### Pre-commit 钩子
```yaml
repos:
  - repo: https://github.com/PyCQA/bandit
    rev: 1.7.5
    hooks:
      - id: bandit
        args: ['-r', 'src/']

  - repo: https://github.com/PyCQA/safety
    rev: 2.3.4
    hooks:
      - id: safety
        args: ['check']

  - repo: https://github.com/Yelp/detect-secrets
    rev: 1.4.0
    hooks:
      - id: detect-secrets
        args: ['--baseline', '.secrets.baseline']
```

## 安全检查清单

### 代码安全
- [ ] 无硬编码密钥
- [ ] 无 SQL 注入漏洞
- [ ] 无 XSS 漏洞
- [ ] 无 CSRF 漏洞
- [ ] 输入验证完整
- [ ] 输出编码正确

### 依赖安全
- [ ] 无已知漏洞
- [ ] 依赖版本最新
- [ ] 依赖来源可信
- [ ] 依赖完整性验证

### 访问控制
- [ ] 认证机制强
- [ ] 授权策略合理
- [ ] 审计日志完整
- [ ] 权限最小化

### 数据保护
- [ ] 敏感数据加密
- [ ] 数据定期备份
- [ ] 隐私合规
- [ ] 数据保留策略

## 质量门禁

- 所有安全检查通过
- 无高危漏洞
- 无中危漏洞（或已评估风险）
- 密钥管理合规
- 访问控制配置正确

## Harness Engineering 最佳实践

- ✅ 用 OPA 策略自动执行安全检查
- ✅ 在 CI/CD 中集成安全扫描
- ✅ 使用命令白名单
- ✅ 限制文件系统操作
- ✅ 实现密钥管理
- ✅ 定期安全审计

## 禁止事项

- ❌ 将密钥提交到代码库
- ❌ 忽略安全检查结果
- ❌ 使用有漏洞的依赖
- ❌ 授予过大的权限
- ❌ 不记录安全事件

## 安全事件响应

### 响应流程
1. **检测**：自动或手动检测安全事件
2. **分析**：分析事件影响和范围
3. **遏制**：遏制事件扩散
4. **消除**：消除威胁
5. **恢复**：恢复系统正常
6. **总结**：总结经验教训

### 响应时间
- **P0 - 严重**：1 小时内响应
- **P1 - 高**：4 小时内响应
- **P2 - 中**：24 小时内响应
- **P3 - 低**：72 小时内响应

## 变更记录

### 1.0.0 (2026-04-03)
- 初始版本
- 实现基础安全策略框架
- 集成安全扫描工具
- 添加 OPA 策略支持