# 排练 · Reflow SDK

双击 **player/song.wav** 听完整的 C → G。**player/sample.wav** 单独演奏第二小节 G4、B4、D5。
如果有离线工作室，打开 Reflow.html 并把 **player/song.mirx** 拖进去编辑整曲，或拖入 **player/bar.mirx** 编辑第二小节。按住 Alt / Option 拖入只试听。

## 渲染整曲或单个小节

安装支持 2024 版的 Rust 工具链。首次构建需要下载 Cargo 依赖。保持 player 和 __CRATE__ 并排。

1. 将工作室导出的 **song.mirx** 或 **bar.mirx** 放进 player。也可以直接在命令里换成其他文件的路径。
2. 将导出的 **bar.rs** 放到 **player/src/bar.rs**。Rust 源码会被编译，务必先确认来源可信。
3. 在解压目录运行相应命令，双击输出的 WAV 试听。

```sh
cd player
cargo run --locked -- song.mirx full.wav
cargo run --locked -- bar.mirx mirx.wav
cargo run --locked -- --rust rust.wav
```

只用 Rust 时可以运行 `cargo run --locked --no-default-features -- --rust rust.wav`，省去 MirVM。
完整 JSON 和整曲 MIRX 都能恢复所有小节。

## Render a song or bar

Open **player/song.wav** to hear C change to G, or **player/sample.wav** for G alone. Drop a trusted Reflow MIRX
into the studio to edit all its bars. Alt/Option-drop to preview. To build the player, use Rust with 2024 edition support and
keep both directories together. Cargo may download dependencies on first use.

The first two commands after **cd player** read a MIRX at runtime. The third compiles **player/src/bar.rs**.
Replace any input file with a trusted export and open the resulting WAV. Add `--no-default-features`
before the first `--` for a Rust-only build. Resume editing with JSON or Song MIRX.

[在 Mirui 应用里接入 / Host API](__CRATE__/CRATE.md) · [采样署名 / Recording credits](__CRATE__/assets/Instruments-CC-BY.txt)
