---
name: continuous-verification
description: 持续验证技能，用于在部署后持续监控和验证系统状态，确保部署质量
version: 1.0.0
author: AI Project Agent
tags: [verification, monitoring, deployment, harness-engineering]
dependencies: []
triggers: ["持续验证", "部署验证", "监控", "健康检查"]
---

# 持续验证（continuous-verification）

## 使用场景

- 部署后需要验证系统状态
- 需要持续监控应用健康度
- 需要自动检测和响应问题
- 需要确保部署质量

## 核心原则

### 1. 部署不是结束
- 部署完成只是开始
- 持续验证系统状态
- 及时发现和响应问题

### 2. 自动化验证
- 自动化健康检查
- 自动化性能监控
- 自动化错误检测

### 3. 快速反馈
- 实时显示验证结果
- 自动通知相关人员
- 快速触发回滚

### 4. 数据驱动
- 基于指标做决策
- 记录历史数据
- 持续优化阈值

## 执行步骤

1. **预部署检查**
   - 验证部署配置
   - 检查依赖服务状态
   - 确认回滚计划

2. **部署时验证**
   - 监控部署进度
   - 检查服务启动状态
   - 验证基本功能

3. **部署后验证（立即）**
   - 运行冒烟测试
   - 检查日志错误
   - 验证关键指标

4. **持续验证（短期）**
   - 监控错误率
   - 检查响应时间
   - 验证业务指标

5. **持续验证（长期）**
   - 监控系统稳定性
   - 跟踪性能趋势
   - 收集用户反馈

6. **问题响应**
   - 自动检测异常
   - 触发告警
   - 执行自动回滚（如需要）

## 验证类型

### 健康检查
- **HTTP 健康检查**：检查 `/health` 端点
- **数据库连接检查**：验证数据库连接
- **外部服务检查**：验证依赖服务可用性
- **资源检查**：检查 CPU、内存、磁盘使用

### 功能验证
- **冒烟测试**：验证核心功能
- **API 测试**：验证关键 API 端点
- **集成测试**：验证系统集成
- **端到端测试**：验证完整用户流程

### 性能验证
- **响应时间**：监控 API 响应时间
- **吞吐量**：监控系统吞吐量
- **资源使用**：监控 CPU、内存、网络使用
- **错误率**：监控错误率和异常

### 业务验证
- **关键指标**：监控业务关键指标
- **用户行为**：分析用户行为数据
- **转化率**：监控转化率变化
- **收入影响**：评估对收入的影响

## 验证配置

### 基础配置

```yaml
verification:
  health_checks:
    - endpoint: /health
      interval: 30s
      timeout: 5s
      expected_status: 200

  smoke_tests:
    - name: "API Health Check"
      endpoint: /api/health
      expected_status: 200

  metrics:
    - name: error_rate
      threshold: 0.01
      window: 5m

    - name: response_time_p95
      threshold: 500ms
      window: 5m
```

### 高级配置（带自动回滚）

```yaml
verification:
  health_checks:
    - endpoint: /health
      interval: 30s
      timeout: 5s
      expected_status: 200

  smoke_tests:
    - name: "API Health Check"
      endpoint: /api/health
      expected_status: 200

    - name: "User Creation"
      endpoint: /api/users
      method: POST
      body: '{"name": "test"}'
      expected_status: 201

  metrics:
    - name: error_rate
      threshold: 0.01
      window: 5m
      action: rollback

    - name: response_time_p95
      threshold: 500ms
      window: 5m
      action: alert

  rollback:
    enabled: true
    conditions:
      - error_rate > 0.05
      - response_time_p95 > 1000ms
      - health_check_failures > 3
    delay: 5m
```

## 监控指标

### 系统指标
- CPU 使用率
- 内存使用率
- 磁盘使用率
- 网络流量

### 应用指标
- 请求速率
- 响应时间（P50, P95, P99）
- 错误率
- 队列长度

### 业务指标
- 活跃用户数
- 交易量
- 转化率
- 收入

## 告警策略

### 告警级别
- **P0 - 严重**：立即回滚，电话通知
- **P1 - 高**：立即处理，短信通知
- **P2 - 中**：尽快处理，邮件通知
- **P3 - 低**：计划处理，日志记录

### 告警规则
```yaml
alerts:
  - name: HighErrorRate
    condition: error_rate > 0.05
    duration: 5m
    severity: P0
    actions:
      - rollback
      - notify_oncall

  - name: SlowResponse
    condition: response_time_p95 > 1000ms
    duration: 10m
    severity: P1
    actions:
      - notify_team
      - create_ticket
```

## 验收清单

- [ ] 健康检查配置完成
- [ ] 冒烟测试通过
- [ ] 性能指标正常
- [ ] 业务指标稳定
- [ ] 告警配置完成
- [ ] 回滚机制测试通过
- [ ] 监控面板可用

## 质量门禁

- 所有健康检查通过
- 错误率 < 1%
- 响应时间 P95 < 500ms
- 无 P0/P1 告警
- 回滚机制可用

## Harness Engineering 最佳实践

- ✅ 在部署后配置持续验证
- ✅ 不是部署完就不管
- ✅ 自动化健康检查和监控
- ✅ 配置自动回滚机制
- ✅ 基于指标做决策
- ✅ 快速反馈和响应

## 禁止事项

- ❌ 部署后不进行验证
- ❌ 忽略持续验证的告警
- ❌ 没有回滚计划
- ❌ 手动执行验证
- ❌ 只验证一次就结束

## 变更记录

### 1.0.0 (2026-04-03)
- 初始版本
- 实现基础持续验证框架
- 集成自动回滚机制
- 添加监控和告警支持