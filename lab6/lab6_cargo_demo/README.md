# Lab 6 Cargo Demo

按对话中的 5 个章节整理的 Rust 演示代码：

- `ch1_signal_kill`：信号与 `kill()`
- `ch2_thread_shared_memory`：线程间 `Arc<RwLock<T>>`
- `ch3_fork_arc_fail`：`fork()` 后智能指针失效
- `ch4_named_pipe`：命名管道（FIFO）
- `ch5_summary`：总结输出

## 运行方式

```bash
cargo run --bin ch1_signal_kill
cargo run --bin ch2_thread_shared_memory
cargo run --bin ch3_fork_arc_fail
cargo run --bin ch4_named_pipe
cargo run --bin ch5_summary
```

命名管道示例使用 `/tmp/lab6_pipe`。如果之前残留，可先执行：

```bash
rm -f /tmp/lab6_pipe
```
