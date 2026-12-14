# mirui-reflow · 排练

让 Mirui 的布局决定音符的起点与时长。工作室、动态模块和 Rust 组件共用同一套布局读谱逻辑。

Reflow turns Mirui layout geometry into music. An editor, a MirVM module and a Rust component can play the same bar.

## 从 crates.io 开始 / Start with crates.io

[mirui-reflow 0.6.0](https://crates.io/crates/mirui-reflow/0.6.0) · [API](https://docs.rs/mirui-reflow/0.6.0/reflow/) · [完整示例 / Complete example](https://github.com/W-Mai/reflow/blob/main/examples/first_song.rs)

```sh
cargo new --bin reflow-demo
cd reflow-demo
cargo add mirui-reflow@=0.6.0 --rename reflow --no-default-features --features compiler,render
```

将 [first_song.rs](https://github.com/W-Mai/reflow/blob/main/examples/first_song.rs) 复制到 `src/main.rs`，运行 `cargo run`。两小节的 C → G 会生成 `song.rs`、`song.mirx` 和 `song.wav`。示例会核对原生 Rust 和 MirVM 的音符时间与 WAV 字节。

Copy [first_song.rs](https://github.com/W-Mai/reflow/blob/main/examples/first_song.rs) to `src/main.rs` and run `cargo run`. The two-bar C to G progression produces an editable RS, a playable MIRX and a stereo WAV. Both renderers must agree on timing and audio.

```text
2 bars · 6 notes · 108 BPM · 142222 frames · Rust and MirVM match
```

## 一份可编辑的 Rust 乐谱 / A playable Rust score

工作室的工程文件是一条 `reflow::song!` 声明。整曲和单小节共用语法。下面的声明既可单独存成 `.rs` 拖回工作室，也可以作为 Rust 模块编译，得到 `score()`。

Save the `reflow::song!` declaration in its own `.rs` file. Drop it into the studio or compile it as a module. The macro defines a function named `score()`.

```rust
reflow::song! {
    Song("折返", bpm: 112) {
        Bar(C, Major) {
            Row() { Note(C4, Bell) Note(E4, Bell) Note(G4, Bell, grow: 2) }
        }
        Bar(G, Major) {
            Row() { Note(G4, Bell) Rest(B4, Bell) Note(D5, Bell, ratchet: 2) }
        }
    }
}
```

默认从左向右扫谱。`Row` 让音符依次发声，`Column` 让音符同时发声，`grow` 决定分到的空间。把第一小节的 `Row` 换成 `Column`，就能把分解和弦变成齐奏。`Rest` 记住静音前的音色和音高。省略 `id` 时，读谱器会在小节内分配编号。

By default the playhead travels right. Change the first `Row` to a `Column` to hear a chord instead of three successive notes. The layout allocates space using `grow`. Muted pads retain their pitch and instrument. IDs are optional and unique within a bar.

`Score::from_rust(text)?` 仅解析这一条声明，不执行用户代码。`Score::to_rust()?` 输出规范格式，保留音乐和布局，重写缩进、编号缺省值和音名，不保留注释或播放位置。只接受当前格式，不迁移旧工程。

`Score::from_rust(text)?` reads a single declaration without executing Rust. `Score::to_rust()?` normalizes spelling and whitespace and emits explicit IDs. Comments and playhead position are transient. Only current-format projects are accepted.

## 导出与试听 / Exports and playback

| 文件 / File | 怎么用 | What to do |
| --- | --- | --- |
| `song.rs` | 保存整首，包含和弦与轮换规则。 | Drag back to edit the entire song or open in a text editor. |
| `bar.rs` | 保存当前小节这一轮的排列。 | Edit this pass of the active bar. |
| `song.mirx` · `bar.mirx` | 同一份源码加可演奏模块。拖入编辑，按住 Alt / Option 拖入试听。 | Drop to edit. Alt/Option-drop to preview or download a WAV. |
| `bar.wav` | 双击听，或拖入编曲软件。 | Play the audio in a media player or DAW. |

使用源码仓库的 `python3 tools/sdk.py` 构建并解压同版 SDK，先听 `player/song.wav` 的 C → G，再听 `player/sample.wav` 的 G。前两条播放命令直接读取文件，最后一条编译 `player/src/bar.rs`。从 SDK 根目录运行，使用支持 Rust 2024 的工具链。首次构建可能需要联网下载依赖。

Build the matching SDK with `python3 tools/sdk.py` in the repository and extract it. Listen to `player/song.wav` for both bars or `player/sample.wav` for G alone. Run these commands from the extracted SDK directory with a Rust 2024 toolchain. The first two renders read files at runtime. The last one uses the compiled `player/src/bar.rs` module.

```sh
cd player
cargo run --locked --no-default-features -- C-to-G.rs rs.wav
cargo run --locked -- song.mirx full.wav
cargo run --locked --no-default-features -- --rust bar.wav
```

## 作为库接入 / Use as a library

包名为 `mirui-reflow`，Rust 导入名为 `reflow`。以下配置适合播放 MIRX 和离线渲染。实时接入自己的 Mirui 应用时再添加 `mirui`。编译 MIRX 时把 `mirvm` 换成 `compiler`。

The registry package is `mirui-reflow`. The Rust crate is `reflow`. Use this configuration to play MIRX and render audio. Add `mirui` for a live host. Replace `mirvm` with `compiler` to build MIRX files.

```toml
[dependencies]
reflow = { package = "mirui-reflow", version = "=0.6.0", default-features = false, features = ["mirvm", "render"] }
# Live hosts only
mirui = { version = "=0.61.2", default-features = false, features = ["audio", "std", "quad-aa"] }
```

| Cargo feature | API | 用途 / Purpose |
| --- | --- | --- |
| 无 / none | `music`, `score`, `harmony`, `song!` | 读写与演奏 Rust 乐谱 / Read, write and play Rust scores |
| `studio` (default) | `reflow::install` | 含字体的完整编辑器 / The complete editor with fonts |
| `mirvm` | `vm::install`, `vm::mount` | 动态加载、热替换 / Load and reload at runtime |
| `render` | `render::Take` | 读音符时间、取立体声采样和 WAV / Note timings, stereo frames and WAV |
| `compiler` | `vm::compile_song`, `vm::compile` | 把乐谱编译为 MIRX，含 mirvm / Compile a score to MIRX, includes mirvm |

### MIRX

启用 `compiler` 后，`vm::compile_song(&score)?` 从第一小节起编译一轮，每小节一个 MODULE，按播放顺序排列。META 中的 `reflow.song.rs.v2` 保存整份声明。`vm::compile(&score, lap)?` 编译当前小节，`reflow.score.rs.v2` 保存当轮排列。用 `vm::open_score(bytes)?` 直接取得 `Score`。源码缺失、模块数量或校验值不符都会报错。

With `compiler`, use `vm::compile_song(&score)?` for a full pass from bar one or `vm::compile(&score, lap)?` for the current bar. With `mirvm`, `vm::open_score(bytes)?` returns a `Score`. The SHA-256 digest covers the source and ordered modules. It detects mismatches but does not establish authorship. Only execute trusted modules or compile trusted code.

### 取音频 / Getting the audio

```rust
# #[cfg(all(feature = "mirvm", feature = "render"))]
fn convert(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let take = reflow::render::Take::from_mirx(bytes)?;
    println!("{} bars, {} BPM, {} notes", take.bars(), take.bpm(), take.notes().len());
    Ok(take.wav())
}
```

Rust 文件放在 `src/bar.rs`，入口写 `mod bar;`。用 `reflow::render::Take::from_score(&bar::score())?` 取得同一种结果。
`notes()` 返回起音和时长，单位为采样帧。`stereo()` 返回双声道浮点帧。`wav()` 返回 32 kHz、16 位、立体声 PCM 文件。离线混音使用工作室的采样和合成音色，按整份文件的时长输出，音符可跨小节自然衰减，末尾淡出，不含浏览器混响。

For a source file, declare `mod bar;` and call `reflow::render::Take::from_score(&bar::score())?`. Both paths expose note times in frames, stereo f32 frames and 32 kHz 16-bit stereo WAV. The dry mix sustains tails across bar lines and fades at the end of the file. The browser's room effect is separate.

### 实时接入 / Live playback

宿主提供默认控件、默认系统、时钟及接到音频设备的 `AudioPlugin`，持续驱动 Mirui 帧循环。每个播放器同时挂一个小节。实时播放器默认用振荡器，可用 `clock.set_player` 接入自定义音源。

The live host supplies default widgets, systems, a clock, an AudioPlugin connected to the audio device and a running Mirui frame loop. Keep one active measure per player. Live playback uses oscillators unless the host supplies a custom player.

**Rust**　在用户操作时调用 `let clock = bar::score().mount(&mut app);`，它会安装播放器并自动开始。已有 `music::install` 返回的时钟时，用 `bar::score().attach(&mut app, parent, &clock);` 挂到指定父节点，再调用 `clock.start();`。

Call `bar::score().mount(&mut app)` to start a player that advances through the bars. To reuse an existing transport, call `Score::attach` under your chosen parent, then start the clock.

**MIRX**　`vm::mount` 挂载主模块，即整曲的第一小节。需要控制小节切换时，先用 `let bars = vm::sequence(bytes)?;`，再用 `vm::mount_module(app, parent, &bars[0])`。在小节边界调用 `mounted.reload_module(app, &bars[i])`。自建运行时可参考 `vm::BAR_FUEL` 设置执行预算。

`vm::mount` loads the primary bar. To drive a live playhead, use `vm::sequence(bytes)?`, `vm::mount_module` for the first bar and `mounted.reload_module` on each downbeat. For a custom runtime, allow `vm::BAR_FUEL` per callback for dense bars. Use `render::Take::from_mirx` for automatic full-length rendering.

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

用 `mounted.reload(&mut app, bytes)` 热替换，`mounted.unmount(&mut app)` 卸载。已有 `ModuleResourcesPlugin` 时，注册 `reflow::vm::ReflowApi` 并用 `vm::bind` 代替 `vm::install`。Reflow 模块导出 `bar` 组合，使用 `reflow` 的 `Meter` 和 `Note`。`Note` 直接携带摇摆、人性化与连击参数。

Keep both handles. Call `clock.start()` from a user gesture. Use `MountedBar::reload` or `unmount` to replace or remove the module. A host with its own ModuleResourcesPlugin must register ReflowApi (v2) and call `vm::bind` instead of `vm::install`.

## 命名与示例 / Names and demos

调用 `score.rename("月下渡口")?` 修改当前乐谱。曲名留空时，工作室显示本地化名称。`reflow::score::songs::song(4)` 取出《渡灯》的独立副本。

Call `score.rename("Moonlit Crossing")?` on a score. An empty `title` uses the localized default. The zither is `Instrument::Zither`. The drum studies begin at `songs::DRUMS`. The four new sounds are `Instrument::Tom`, `Instrument::Rim`, `Instrument::Clap` and `Instrument::Crash`. To render all fourteen RS, MIRX and WAV sets, run `cargo run --example render_songs --no-default-features --features compiler,render -- target/songs` in the library directory.

用 `score::pattern::Pattern` 铺节奏，`Score::paint` 写入单音，`Score::groove` 调整摇摆、人性化与连击。

See `examples/quick_beat.rs` for a four-bar piece using `Pattern::stamp`, `Score::paint` and `Score::groove`.

## 从完整乐谱生成文件 / Build from Rust

在库目录内运行。`all` 从头导出一轮整曲。也可以指定从 1 开始的小节号，按第一轮排列导出单个小节。

Run from the library directory. Use `all` for one full pass, or a one-based bar number for a single bar in its initial orbit order.

```sh
cargo run --example compile_bar --features compiler -- docs/C-to-G.rs all song.mirx
cargo run --example play_bar --features mirvm,render -- song.mirx full.wav
cargo run --example compile_bar --features compiler -- docs/C-to-G.rs 1 bar.mirx
cargo run --example compile_bar --features compiler -- docs/C-to-G.rs 1 bar.rs
cargo run --example play_bar --features mirvm,render -- bar.mirx bar.wav
```

根音 C = 0，B = 11。`Edit::Step` 按级数移动，`Edit::Pitch` 按半音移动。`Change::Replace` 保留音高，`Change::Remap` 保留级数。

Root indices run from C = 0 to B = 11. Replace preserves pitches and Remap preserves degrees.

## 首调与固定调 / Note labels

`reflow::notation` 可以独立于工作室使用。将 `anchor` 设为 `Anchor::Song`、`Anchor::Chord` 或 `Anchor::Root(7)`，分别按全曲、当前和弦或指定的 G 读谱。

The label API works without the studio feature. Fixed Do uses C. Movable Do can follow the song, the current chord or a chosen pitch class. Pass `false` as the last argument to hide the octave.

```rust
use reflow::{notation::{Anchor, Mode, Notation}, score::preset};

let score = preset(6);
let view = Notation { mode: Mode::Movable, anchor: Anchor::Root(7), numbers: false };
assert_eq!(view.label(&score, score.chord(), 67, true), "Do4");
let fixed = Notation { mode: Mode::Fixed, ..view };
assert_eq!(fixed.label(&score, score.chord(), 67, true), "Sol4");
```

## 授权与来源 / Licensing and credits

Reflow 源码采用 `MIT OR Apache-2.0` 双许可。采样和字体保留原授权。

Reflow source is licensed under your choice of MIT or Apache-2.0. Both `LICENSE-MIT` and `LICENSE-APACHE` ship with the crate. See `assets/Instruments-CC-BY.txt` for CC BY 3.0 sample credits and `assets/UI-Geist-OFL.txt` and `assets/NotoSansSC-OFL.txt` for font licenses.
