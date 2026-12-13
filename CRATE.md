# mirui-reflow · 排练

让 Mirui 的布局决定音符的起点与时长。工作室、动态模块和 Rust 组件共用同一套布局读谱逻辑。

Reflow turns Mirui layout geometry into music. An editor, a MirVM module and a Rust component can play the same bar.

## 快编预览 / Quick compose preview

用 `score::pattern::Pattern` 铺节奏，`Score::paint` 写入单音，`Score::groove` 调整摇摆、人性化与连击。完整示例见 `examples/quick_beat.rs`。导出带律动的乐谱请使用同版 SDK。手写的 `Sound` 结构体可用 `..Sound::new(instrument, pitch)` 补齐默认律动。

See `examples/quick_beat.rs` for a four-bar example with `Pattern::stamp`, `Score::paint` and `Score::groove`. Use the matching preview SDK for exports with groove settings. Set `feel: Feel::STRAIGHT` in existing `Sound` literals or use `Sound::new`.

## 拿到文件之后 / Using an export

| 文件 / File | 怎么用 | What to do |
| --- | --- | --- |
| `Reflow.score.json` | 拖回工作室继续编辑整首曲子。保留和弦、临时变音与轮换规则。 | Reopen the full score, including harmony and orbit rules. |
| `song.mirx` | 拖回工作室编辑整曲。按住 Alt / Option 拖入试听，点 WAV 下载整曲。 | Drop to edit all bars. Alt/Option-drop to preview or save the entire WAV. |
| `bar.wav` | 双击听，或拖入编曲软件。 | Open in a media player or DAW. |
| `bar.mirx` | 直接打开编辑当前小节。Alt / Option 拖入只试听。 | Drop to edit one bar, or Alt/Option-drop to preview. Load at runtime in a Reflow-enabled MirVM host. |
| `bar.rs` | 放到 SDK 的 `player/src/bar.rs`，或作为模块编进自己的 Mirui 应用。 | Compile as a Rust module in the SDK player or your Mirui app. |

启用 `compiler` 后，`vm::compile_song(&score)?` 从第一小节起编译一轮，每小节一个 MODULE，按播放顺序排列。META 中的 `reflow.song.v1` 保存整份乐谱，保留轮换规则。`vm::compile(&score, lap)?` 只编译当前小节，`reflow.score.v1` 保存当轮排列。只加载可信来源的模块和源码。

With `compiler`, `vm::compile_song(&score)?` writes one MODULE per bar in playback order and the entire score in `reflow.song.v1` metadata. `vm::compile(&score, lap)?` captures one bar in its current orbit order with `reflow.score.v1` metadata. Load only trusted modules and source code.

### SDK 快速试听 / First run

解压 SDK，先听 `player/song.wav`，再听 `player/sample.wav`。前者是完整的 C → G，后者只取 G 小节。使用支持 2024 版的 Rust 工具链，在解压目录运行下面的命令。首次构建可能需要联网下载依赖。

Compare `player/song.wav` (C to G) and `player/sample.wav` (G alone). From the extracted SDK folder, use a Rust toolchain with 2024 edition support. Open the resulting WAV to listen.

```sh
cd player
cargo run --locked -- song.mirx full.wav
cargo run --locked -- bar.mirx mirx.wav
cargo run --locked -- --rust rust.wav
```

整曲和单小节共用同一个播放器，运行时即可指定 MIRX 路径。换 Rust 源码需要替换 `player/src/bar.rs` 再编译。只用源码时还可以运行 `cargo run --locked --no-default-features -- --rust rust.wav`。

Change the MIRX path at runtime or replace `player/src/bar.rs` and recompile. Disable default features on the SDK player for a Rust-only build.

## 作为库接入 / Use as a library

0.5.0 可从 [GitHub Release](https://github.com/W-Mai/reflow/releases/tag/v0.5.0) 下载，尚未发布到 crates.io。包名为 `mirui-reflow`，在 Rust 中使用 `reflow`。假设应用目录和解压的库目录并排，配置如下。

Download the 0.5.0 SDK from [GitHub Releases](https://github.com/W-Mai/reflow/releases/tag/v0.5.0). Set the path to the extracted library or this checkout. Add Mirui directly when compiling an exported Rust file or building a live host.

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
| `render` | `render::Take` | 读音符时间、取立体声采样和 WAV / Note timings, stereo frames and WAV |
| `compiler` | `vm::compile_song`, `vm::compile` | 把乐谱编译为 MIRX，含 mirvm / Compile a score to MIRX, includes mirvm |

### 打开乐谱 / Recover an editable score

启用 `mirvm`，调用 `reflow::vm::open_score(bytes)?`。返回值的 `score` 包含所有小节，从第一小节开始。若 `legacy` 为真，旧模块只保留了演奏时的布局。原和弦、轮换规则和静音前的声音无法推回，默认使用 C 与静音占位。

With `mirvm`, call `reflow::vm::open_score(bytes)?` to recover every bar in `score`. Check `legacy` for older modules. Legacy recovery mounts a trusted module, reads the layout and defaults to C and muted spacers. A legacy module cannot supply its original harmony, orbit flags or muted sounds.

### 取音频 / Getting the audio

```rust
# #[cfg(all(feature = "mirvm", feature = "render"))]
fn convert(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let take = reflow::render::Take::from_mirx(bytes)?;
    println!("{} bars, {} BPM, {} notes", take.bars(), take.bpm(), take.notes().len());
    Ok(take.wav())
}
```

Rust 文件放在 `src/bar.rs`，入口写 `mod bar;`。用 `reflow::render::Bar::from_rust(bar::mount)?` 取得同一种结果。
`notes()` 返回起音和时长，单位为采样帧。`stereo()` 返回双声道浮点帧。`wav()` 返回 32 kHz、16 位、立体声 PCM 文件。离线混音使用工作室的采样和合成音色，按整份文件的时长输出，音符可跨小节自然衰减，末尾淡出，不含浏览器混响。

For a source file, declare `mod bar;` and call `reflow::render::Bar::from_rust(bar::mount)?`. Both paths expose note times in frames, stereo f32 frames and 32 kHz 16-bit stereo WAV. The dry mix sustains tails across bar lines and fades at the end of the file. The browser's room effect is separate.

### 实时接入 / Live playback

宿主提供默认控件、默认系统、时钟及接到音频设备的 `AudioPlugin`，持续驱动 Mirui 帧循环。每个播放器同时挂一个小节。实时播放器默认用振荡器，可用 `clock.set_player` 接入自定义音源。

The live host supplies default widgets, systems, a clock, an AudioPlugin connected to the audio device and a running Mirui frame loop. Keep one active measure per player. Live playback uses oscillators unless the host supplies a custom player.

**Rust**　在用户操作时调用 `let clock = bar::mount(&mut app);`，它会安装播放器并自动开始。已有 `music::install` 返回的时钟时，用 `bar::attach(&mut app, parent, &clock);` 挂到指定父节点，再调用 `clock.start();`。

Call `bar::mount` once to create and start a new player. To reuse an existing transport, call `bar::attach` under your chosen parent, then start the clock.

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

用 `mounted.reload(&mut app, bytes)` 热替换，`mounted.unmount(&mut app)` 卸载。已有 `ModuleResourcesPlugin` 时，注册 `reflow::vm::ReflowApi` 和 `reflow::vm::GrooveApi` 并用 `vm::bind` 代替 `vm::install`。Reflow 模块导出 `bar` 组合，使用 `reflow` 的 `Meter` 和 `Note`。带律动的音块还会使用 `groove::Timing`。

Keep both handles. Call `clock.start()` from a user gesture. Use `MountedBar::reload` or `unmount` to replace or remove the module. A host with its own ModuleResourcesPlugin must register both ReflowApi and GrooveApi and call `vm::bind` instead of `vm::install`.

## 命名与示例 / Names and demos

调用 `score.rename("月下渡口")?` 修改当前乐谱。旧文件缺省的 `title` 为空字符串，工作室会根据语言显示示例名或默认名。`reflow::score::songs::song(4)` 取出《渡灯》的独立副本。

Call `score.rename("Moonlit Crossing")?` on a score. An empty `title` uses the localized default. The zither is `Instrument::Zither`. The drum studies begin at `songs::DRUMS`. The four new sounds are `Instrument::Tom`, `Instrument::Rim`, `Instrument::Clap` and `Instrument::Crash`. To render all fourteen editable MIRX files and matching WAVs, run `cargo run --example render_songs --no-default-features --features compiler,render -- target/songs` in the library directory.

## 从完整乐谱生成文件 / Build from JSON

在库目录内运行。`all` 从头导出一轮整曲。也可以指定从 1 开始的小节号，按第一轮排列导出单个小节。

Run from the library directory. Use `all` for one full pass, or a one-based bar number for a single bar in its initial orbit order.

```sh
cargo run --example compile_bar --features compiler -- Reflow.score.json all song.mirx
cargo run --example play_bar --features mirvm,render -- song.mirx full.wav
cargo run --example compile_bar --features compiler -- Reflow.score.json 1 bar.mirx
cargo run --example compile_bar --features compiler -- Reflow.score.json 1 bar.rs
cargo run --example play_bar --features mirvm,render -- bar.mirx bar.wav
```

`Score::from_json` 兼容旧谱。根音 C = 0，B = 11。`Edit::Step` 按级数移动，`Edit::Pitch` 按半音移动。`Change::Replace` 保留音高，`Change::Remap` 保留级数。

Use `Score::from_json` for legacy scores. Root indices run from C = 0 to B = 11. Replace preserves pitches and Remap preserves degrees.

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

## 来源 / Credits

Third-party notices are included under `assets/`. See `assets/Instruments-CC-BY.txt` for recording credits. A source license for Reflow itself has not yet been selected.
