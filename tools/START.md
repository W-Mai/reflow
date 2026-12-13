# 排练 · Reflow SDK

双击 **player/song.wav** 听完整的 C → G。**player/sample.wav** 单独演奏第二小节 G4、B4、D5。
将 **player/C-to-G.rs** 或 **player/song.mirx** 拖回同版工作室即可编辑整曲。按住 Alt / Option 拖入 MIRX 只试听。

## 渲染整曲或单个小节

使用支持 Rust 2024 的工具链，保持 player 和 __CRATE__ 并排。在解压目录运行下列命令。首次构建可能需要联网下载依赖。

```sh
cd player
cargo run --locked --no-default-features -- C-to-G.rs rs-song.wav
cargo run --locked -- song.mirx full.wav
cargo run --locked -- bar.mirx mirx.wav
cargo run --locked --no-default-features -- --rust rust.wav
```

前三条播放命令可直接换成自己的 `.rs` 或 `.mirx` 路径。`.rs` 必须为一条 `reflow::song!` 声明，读谱时不会执行 Rust。最后一条命令使用编译进播放器的 **player/src/bar.rs**，可换成可信的整曲或小节源码重新构建。仅使用 Rust 时可关闭默认特性以去掉 MirVM。

## Render a song or bar

Listen to **player/song.wav** for the C to G progression, or **player/sample.wav** for G alone. Drop **player/C-to-G.rs** or **player/song.mirx** into the matching studio to edit both bars. Alt/Option-drop a MIRX to preview it.

Use a Rust 2024 toolchain and keep the directories together. Cargo may download dependencies on first use. Run the commands above from the extracted SDK directory. The player reads a single `reflow::song!` declaration from an RS file or loads a Reflow MIRX at runtime. The final command uses the compiled **player/src/bar.rs** module. Only compile trusted code. Disable default features for a Rust-only player.

[在 Mirui 应用里接入 / Host API](__CRATE__/CRATE.md) · [采样署名 / Recording credits](__CRATE__/assets/Instruments-CC-BY.txt)
