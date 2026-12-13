# 排练 · Reflow SDK

双击 **player/sample.wav** 听示例。它来自 **C-to-G.json** 的第二小节，G4、B4、D5。
如果有离线工作室，打开 Reflow.html 并把 **player/bar.mirx** 拖进去直接编辑。按住 Alt / Option 拖入只试听。

## 渲染自己的小节

安装支持 2024 版的 Rust 工具链。首次构建需要下载 Cargo 依赖。保持 player 和 __CRATE__ 并排。

1. 将工作室导出的 **bar.mirx** 放进 player。也可以直接在命令里换成其他文件的路径。
2. 将导出的 **bar.rs** 放到 **player/src/bar.rs**。Rust 源码会被编译，务必先确认来源可信。
3. 在解压目录运行相应命令，双击输出的 WAV 试听。两个示例可以分别试用。

```sh
cd player
cargo run --locked -- bar.mirx mirx.wav
cargo run --locked -- --rust rust.wav
```

只用 Rust 时可以运行 `cargo run --locked --no-default-features -- --rust rust.wav`，省去 MirVM。
在工作室重新编辑时请打开完整 JSON。

## Render your own bar

Open **player/sample.wav** to hear the second bar of **C-to-G.json**. Drop a trusted Reflow MIRX
into the studio to edit the bar. Alt/Option-drop to preview. To build the player, use Rust with 2024 edition support and
keep both directories together. Cargo may download dependencies on first use.

The first command after **cd player** reads a MIRX at runtime. The second compiles **player/src/bar.rs**.
Replace either file with a trusted export and open the resulting WAV. Add `--no-default-features`
before the first `--` for a Rust-only build. Use JSON to edit the full score.

[在 Mirui 应用里接入 / Host API](__CRATE__/CRATE.md) · [采样署名 / Recording credits](__CRATE__/assets/Instruments-CC-BY.txt)
