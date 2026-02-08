# Pinocchio Escrow (Blueshift 挑战)

基于 [Blueshift Pinocchio 托管挑战](https://learn.blueshift.gg/zh-CN/challenges/pinocchio-escrow) 实现的 Solana 托管程序，参考 [blueshift_escrow_study](https://github.com/Likeben-boy/blueshift_escrow_study)。

## 功能

- **Make (创建)**：创建者存入 Token A，指定希望获得的 Token B 数量
- **Take (接受)**：接受者用 Token B 交换金库中的 Token A
- **Refund (退款)**：创建者取消托管并取回 Token A

## 前置要求

- Rust 工具链：`rustup default stable`
- Solana CLI：用于部署与验证

## 构建

```bash
# 构建 SBF 程序（用于部署到 Solana）
cargo build-sbf
```

部署产物在 `target/deploy/blueshift_escrow.so`。

## 验证挑战

1. 打开 [Blueshift 挑战验证页](https://learn.blueshift.gg/zh-CN/challenges/pinocchio-escrow/verify)
2. 连接钱包
3. 按页面说明部署并验证程序

## 项目结构

```
src/
├── lib.rs           # 入口与指令路由
├── state.rs         # Escrow 状态
├── errors.rs        # 自定义错误
└── instructions/
    ├── mod.rs
    ├── helpers.rs   # 账户校验与初始化
    ├── make.rs      # 创建托管
    ├── take.rs      # 接受托管
    └── refund.rs    # 退款
```

## 程序 ID

挑战固定程序 ID：`22222222222222222222222222222222222222222222`（即 `HTXVJ8DD6eSxkVyDwgddxGw8cC8j6kXda3BUipA43Wvs` 的字节形式）。
