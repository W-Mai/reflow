# mirui-reflow · 排练

让 Mirui 的布局决定音符的起点与时长。工作室、动态模块和 Rust 组件共用同一套布局读谱逻辑。

Reflow turns Mirui layout geometry into music. An editor, a MirVM module and a Rust component can play the same bar.

## 拿到文件之后 / Using an export

| 文件 / File | 怎么用 | What to do |
| --- | --- | --- |
| `Reflow.score.json` | 拖回工作室继续编辑整首曲子。保留和弦、临时变音与轮换规则。 | Reopen the full score, including harmony and orbit rules. |
| `bar.wav` | 双击听，或拖入编曲软件。 | Open in a media player or DAW. |
| `bar.mirx` | 直接打开编辑当前小节。Alt / Option 拖入只试听。 | Drop to edit one bar, or Alt/Option-drop to preview. Load at runtime in a Reflow-enabled MirVM host. |
| `bar.rs` | 放到 SDK 的 `player/src/bar.rs`，或作为模块编进自己的 Mirui 应用。 | Compile as a Rust module in the SDK player or your Mirui app. |

后三种文件只取选中的一个小节。新版 MIRX 的 MODULE 保留当轮演奏，META 的 reflow.score.v1 保存可编辑的小节。打开后可撤销。只加载可信来源的模块和源码。

The playable MODULE captures the current bar and order. A separate META entry stores editable source for that bar only. Load only trusted modules and source code.

### SDK 快速试听 / First run

解压 SDK，先听 `player/sample.wav`。两个示例都取自 `C-to-G.json` 第二小节。使用支持 2024 版的 Rust 工具链，在解压目录运行下面的命令。首次构建可能需要联网下载依赖。

Open `player/sample.wav` for a reference. From the extracted SDK folder, use a Rust toolchain with 2024 edition support. Open either WAV after rendering.

```sh
cd player
cargo run --locked -- bar.mirx mirx.wav
cargo run --locked -- --rust rust.wav
```

换一份 MIRX 只要改第一个命令的输入路径。换 Rust 源码需要替换 `player/src/bar.rs` 再编译。只用源码时还可以运行 `cargo run --locked --no-default-features -- --rust rust.wav`。

Change the MIRX path at runtime or replace `player/src/bar.rs` and recompile. Disable default features on the SDK player for a Rust-only build.

## 作为库接入 / Use as a library

0.5.0 目前仅供本地验证，尚未发布到 crates.io。包名为 `mirui-reflow`，在 Rust 中使用 `reflow`。假设应用目录和解压的库目录并排，配置如下。

This is a local 0.5.0 build. Set the path to the extracted library or this checkout. Add Mirui directly when compiling an exported Rust file or building a live host.

```toml
[dependencies]
reflow = { package = "mirui-reflow", path = "../mirui-reflow-0.5.0", default-features = false, features = ["mirvm", "render"] }
mirui = { version = "=0.61.2", default-features = false, features = ["audio", "std", "quad-aa"] }
```

| Cargo feature | API | 用途 / Purpose |
| --- | --- | --- |
| 无 / none | `music`, `score`, `harmony`, `rust_bar` | 自定义布局与静态 Rust 小节 / Live Rust bars and layout instruments |
| `studio` (default) | `reflow::install` | 含字体的完整编辑器 / The complete editor with fonts |
| `mirvm` | `vm::install`, `vm::mount` | 动态加载、热替换 / Load and reload at runtime |
| `render` | `render::Bar` | 读音符时间、取立体声采样和 WAV / Note timings, stereo frames and WAV |
| `compiler` | `vm::compile` | 把乐谱编译为 MIRX，含 mirvm / Compile a score to MIRX, includes mirvm |

### 打开小节 / Recover an editable bar

启用 `mirvm`，调用 `reflow::vm::open_score(bytes)?`。返回值的 `score` 是可编辑的单小节乐谱。若 `legacy` 为真，旧模块只保留了演奏时的布局。原和弦、轮换规则和静音前的声音无法推回，默认使用 C 与静音占位。

With `mirvm`, call `reflow::vm::open_score(bytes)?` and read `score` and `legacy`. Legacy recovery mounts a trusted module, reads the layout and defaults to C and muted spacers. A legacy module cannot supply its original harmony, orbit flags or muted sounds.

### 取音频 / Getting the audio

```rust
# #[cfg(all(feature = "mirvm", feature = "render"))]
fn convert(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let bar = reflow::render::Bar::from_mirx(bytes)?;
    println!("{} BPM, {} notes", bar.bpm(), bar.notes().len());
    Ok(bar.wav())
}
```

Rust 文件放在 `src/bar.rs`，入口写 `mod bar;`。用 `reflow::render::Bar::from_rust(bar::mount)?` 取得同一种结果。
`notes()` 返回起音和时长，单位为采样帧。`stereo()` 返回双声道浮点帧。`wav()` 返回 32 kHz、16 位、立体声 PCM 文件。离线混音使用工作室的采样和合成音色，保留一个小节的长度，末尾淡出，不含浏览器混响。

For a source file, declare `mod bar;` and call `reflow::render::Bar::from_rust(bar::mount)?`. Both paths expose note times in frames, stereo f32 frames and 32 kHz 16-bit stereo WAV. The dry studio mix fades at the bar boundary. The browser's room effect is separate.

### 实时接入 / Live playback

宿主提供默认控件、默认系统、时钟及接到音频设备的 `AudioPlugin`，持续驱动 Mirui 帧循环。每个播放器同时挂一个小节。实时播放器默认用振荡器，可用 `clock.set_player` 接入自定义音源。

The live host supplies default widgets, systems, a clock, an AudioPlugin connected to the audio device and a running Mirui frame loop. Keep one active measure per player. Live playback uses oscillators unless the host supplies a custom player.

**Rust**　在用户操作时调用 `let clock = bar::mount(&mut app);`，它会安装播放器并自动开始。已有 `music::install` 返回的时钟时，用 `bar::attach(&mut app, parent, &clock);` 挂到指定父节点，再调用 `clock.start();`。

Call `bar::mount` once to create and start a new player. To reuse an existing transport, call `bar::attach` under your chosen parent, then start the clock.

**MIRX**　为宿主安装一次 Reflow 扩展并挂载模块。保留返回值，在用户操作时调用 `clock.start()`。

```rust
use mirui::prelude::*;

# #[cfg(feature = "mirvm")]
fn load<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    bytes: Vec<u8>,
) -> Result<(reflow::music::TransportHandle, reflow::vm::MountedBar), String> {
    let clock = reflow::vm::install(app);
    let parent = app.spawn_root().id();
    let mounted = reflow::vm::mount(app, parent, bytes)
        .map_err(|e| format!("{e:?}"))?;
    Ok((clock, mounted))
}
```

用 `mounted.reload(&mut app, bytes)` 热替换，`mounted.unmount(&mut app)` 卸载。已有 `ModuleResourcesPlugin` 时，注册 `reflow::vm::ReflowApi` 并用 `vm::bind` 代替 `vm::install`。Reflow 模块导出 `bar` 组合，依赖 `reflow` 命名空间下的 `Meter` 和 `Note`。

Keep both handles. Call `clock.start()` from a user gesture. Use `MountedBar::reload` or `unmount` to replace or remove the module. A host with its own ModuleResourcesPlugin must register ReflowApi and call `vm::bind` instead of `vm::install`.

## 从完整乐谱生成文件 / Build from JSON

在库目录内运行。小节从 1 开始计数，扩展名决定导出格式。命令行采用第一轮排列。

Run from the library directory. Select a one-based bar number. The CLI freezes the first orbit order.

```sh
cargo run --example compile_bar --features compiler -- Reflow.score.json 1 bar.mirx
cargo run --example compile_bar --features compiler -- Reflow.score.json 1 bar.rs
cargo run --example play_bar --features mirvm,render -- bar.mirx bar.wav
```

`Score::from_json` 兼容旧谱。根音 C = 0，B = 11。`Edit::Step` 按级数移动，`Edit::Pitch` 按半音移动。`Change::Replace` 保留音高，`Change::Remap` 保留级数。

Use `Score::from_json` for legacy scores. Root indices run from C = 0 to B = 11. Replace preserves pitches and Remap preserves degrees.

## 来源 / Credits

Third-party notices are included under `assets/`. See `assets/Instruments-CC-BY.txt` for recording credits. A source license for Reflow itself has not yet been selected.
