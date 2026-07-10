# Incremental Development Guide

## 1. 创建需求规格

```bash
./scripts/new_spec.sh user-login
```

## 2. 按 AGENTS 角色推进

- Planner: 明确验收标准与边界
- Builder: 实现与测试
- Reviewer: 风险检查与验证
- Release: 更新变更记录

## 3. 本地质量检查

```bash
ruff check .
pytest
```

## 4. 合并前检查

- 规格文件已补全
- 测试通过
- `CHANGELOG.md` 已更新
