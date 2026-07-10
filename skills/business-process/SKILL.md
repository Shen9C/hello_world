---
name: business-process
description: 业务流程编排技能，用于定义和执行各类业务工作流，支持流程建模、状态管理和任务编排
version: 1.0.0
author: AI Project Agent
tags: [business, workflow, process, orchestration, harness-engineering]
dependencies: ["impact-analysis"]
triggers: ["业务流程", "工作流", "流程编排", "业务处理"]
---

# 业务流程编排（business-process）

## 使用场景

- 需要定义和管理复杂的业务流程
- 需要自动化执行多步骤业务任务
- 需要实现状态驱动的业务流转
- 需要支持并行处理和分支逻辑
- 需要与其他技能（如增量开发、CI/CD）协同工作

## 核心原则

### 1. 流程可视化
- 使用流程图或状态机描述业务流程
- 明确每个节点的输入输出
- 清晰标注分支和聚合点

### 2. 状态管理
- 定义明确的状态集合
- 每个状态转换都有触发条件
- 记录状态变更历史

### 3. 任务编排
- 将流程拆分为可独立执行的任务
- 定义任务间的依赖关系
- 支持串行、并行和条件执行

### 4. 异常处理
- 定义流程中的异常场景
- 设置超时和重试机制
- 提供回滚和补偿策略

## 执行步骤

1. **流程分析**
   - 识别业务流程的起点和终点
   - 梳理流程中的关键节点
   - 分析节点间的依赖关系

2. **流程建模**
   - 使用状态机或流程图描述流程
   - 定义每个节点的输入输出
   - 设置分支条件和聚合规则

3. **任务定义**
   - 将流程节点映射为具体任务
   - 定义任务的执行逻辑
   - 设置任务的超时和重试策略

4. **流程编排**
   - 定义任务间的执行顺序
   - 配置并行执行和条件分支
   - 设置流程变量和上下文传递

5. **流程实现**
   - 编写流程执行引擎
   - 实现状态持久化
   - 集成事件通知机制

6. **流程测试**
   - 编写流程单元测试
   - 执行流程集成测试
   - 验证异常处理场景

7. **流程部署**
   - 部署流程执行引擎
   - 配置监控和告警
   - 设置流程版本管理

## 流程模板

### 基础业务流程

```yaml
name: Basic Business Process
version: 1.0.0
description: 基础业务流程模板

states:
  - id: start
    type: initial
    transitions:
      - to: validate_input
        condition: always

  - id: validate_input
    type: task
    action: validate_input_data
    transitions:
      - to: process_data
        condition: input_valid
      - to: reject_request
        condition: input_invalid

  - id: process_data
    type: task
    action: process_business_logic
    transitions:
      - to: finish
        condition: success
      - to: handle_error
        condition: failure

  - id: reject_request
    type: task
    action: notify_rejection
    transitions:
      - to: finish
        condition: always

  - id: handle_error
    type: task
    action: error_handling
    transitions:
      - to: finish
        condition: always

  - id: finish
    type: final
```

### 并行处理流程

```yaml
name: Parallel Processing Process
version: 1.0.0
description: 支持并行处理的业务流程模板

states:
  - id: start
    type: initial
    transitions:
      - to: parallel_tasks
        condition: always

  - id: parallel_tasks
    type: parallel
    branches:
      - id: branch_a
        states:
          - id: task_a1
            type: task
            action: task_a1_logic
          - id: task_a2
            type: task
            action: task_a2_logic
      - id: branch_b
        states:
          - id: task_b1
            type: task
            action: task_b1_logic
          - id: task_b2
            type: task
            action: task_b2_logic
    transitions:
      - to: aggregate_results
        condition: all_completed

  - id: aggregate_results
    type: task
    action: combine_results
    transitions:
      - to: finish
        condition: always

  - id: finish
    type: final
```

## 状态管理

### 状态类型
- **initial**: 流程起始状态
- **task**: 任务执行状态
- **parallel**: 并行分支状态
- **conditional**: 条件判断状态
- **final**: 流程结束状态

### 状态转换规则
- 每个状态必须定义至少一个转换
- 转换必须有明确的条件
- 条件可以是表达式或函数引用

## 异常处理

### 超时处理
- 设置任务执行超时时间
- 超时后自动触发异常处理流程
- 记录超时原因和上下文

### 重试机制
- 配置可重试的任务列表
- 设置重试次数和间隔
- 超过重试次数后触发异常处理

### 回滚策略
- 定义可回滚的操作
- 回滚时按逆序执行补偿操作
- 记录回滚操作日志

## 验收清单

- [ ] 流程定义完整且可执行
- [ ] 状态转换逻辑正确
- [ ] 并行分支执行正常
- [ ] 异常处理流程覆盖
- [ ] 流程测试用例通过
- [ ] 监控和告警配置完成
- [ ] 流程版本管理实现

## 质量门禁

- 流程定义语法校验通过
- 流程测试覆盖率 > 80%
- 所有测试通过
- 异常场景处理正确
- 流程执行性能达标

## Harness Engineering 最佳实践

- ✅ 使用模板标准化流程定义
- ✅ 启用流程执行监控
- ✅ 配置自动化异常处理
- ✅ 设置合理的超时和重试策略
- ✅ 实现流程版本管理
- ✅ 提供流程执行审计日志

## 禁止事项

- ❌ 定义无终止条件的流程
- ❌ 忽略异常处理场景
- ❌ 不进行流程测试就上线
- ❌ 硬编码流程逻辑
- ❌ 无状态持久化的长流程

## 变更记录

### 1.0.0 (2026-07-10)
- 初始版本
- 实现基础业务流程编排能力
- 支持状态机和并行分支
- 集成异常处理机制