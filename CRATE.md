# mirui-reflow · 排练

把 Mirui 的布局当作乐谱。每个音块的起点和长度随布局变化。播放时使用宿主的时钟和音频后端。

Reflow reads note timing from the visible geometry of a Mirui subtree. The host provides the clock, audio output and rendering surface.

## 本地接入 / Local development

This is a local 0.5.0 build. The package is named `mirui-reflow`, and its library is `reflow`. It has not been published to crates.io. The unrelated package named `reflow` on crates.io does not provide this API.

在另一个 Rust 项目中，把下面的路径改为本仓库或解压后的 crate 目录。使用社区版 Mirui 0.61.2。精简播放器只需开启 `mirvm`。在宿主内部编译乐谱时开启 `compiler` 即可。

Set the path to this checkout or to the extracted crate directory. For example, if you extracted the SDK beside your project, use the following configuration.

```toml
[dependencies]
reflow = { package = "mirui-reflow", path = "../mirui-reflow-0.5.0", features = ["mirvm"] }
mirui = { version = "=0.61.2", default-features = false, features = ["audio", "std", "quad-aa"] }
```

| Feature | 用法 / Purpose |
| --- | --- |
| Default | `reflow::install` mounts the editor. `music::install` plays a custom `Measure` with `Voice` components. |
| `mirvm` | Play a compiled bar via `vm::install` and `vm::mount`. No compiler required. |
| `compiler` | Adds `vm::compile` to generate MIRX bytes with mircc. Includes `mirvm`. |

## 小节和弦 / Bar harmony

```rust
use reflow::{harmony::{Change, Chord, Quality}, score::{Edit, preset}};

let mut score = preset(6);
let id = score.active().focus();
score.apply(id, Edit::CopyBar).unwrap();
score.apply(id, Edit::Reharmonize(Chord::new(7, Quality::Major), Change::Remap)).unwrap();
assert_eq!(score.sound(id).unwrap().pitch, 67);
```

根音按 C = 0 到 B = 11 编号。`Edit::Step` 按级数移动，`Edit::Pitch` 按半音移动。`Change::Replace` 只改基底。`Change::Remap` 保留级数并映射到新和弦。通过 `Score::from_json` 加载旧谱。JSON 保留每小节的和弦与临时变音，Rust 和 MirVM 导出实际音高。

Root indices run from C = 0 to B = 11. Use `Edit::Step` for scale degrees and `Edit::Pitch` for semitones. `Change::Replace` retains pitches, while `Change::Remap` retains degrees. Load legacy files with `Score::from_json`. JSON preserves chord and spelling data. Rust and MirVM export the resolved pitches.

## 演奏动态小节 / Playing a dynamic bar

编辑器里点 **导出 → MirVM**。在宿主里安装默认控件、默认系统和 AudioPlugin，再调用下列函数。挂载后由用户操作触发 `clock.start()`。一个应用安装一次播放器，同时播放一个小节。

Choose **Export → MirVM .mirx**. Install default widgets, default systems and an AudioPlugin on your Mirui app first. Call the following function once, then start the clock from a user gesture. Keep one active measure per player.

```rust
use mirui::prelude::*;

fn attach<B: Surface, F: RendererFactory<B>>(
    app: &mut App<B, F>,
    bytes: Vec<u8>,
) -> Result<reflow::music::TransportHandle, String> {
    let clock = reflow::vm::install(app);
    let parent = app.spawn_root().id();
    let _mounted = reflow::vm::mount(app, parent, bytes)
        .map_err(|e| format!("{e:?}"))?;
    Ok(clock)
}
```

已有 MirVM 资源插件的宿主可注册 `reflow::vm::ReflowApi` 并改用 `reflow::vm::bind`。模块导出 `bar` 组合，使用 `reflow` 命名空间的 `Meter` 和 `Note` 组件。通用 MirVM 宿主需要注册这套扩展。模块只包含当前小节以及当前轮换顺序。整首乐谱请用 JSON 保存。

Hosts with a configured ModuleResourcesPlugin can register `reflow::vm::ReflowApi` and call `reflow::vm::bind` instead of `vm::install`. Keep the returned `MountedBar` to call `reload(app, bytes)` or `unmount(app)`. The module exports a `bar` compose function and imports the Reflow extension. It captures the current bar and orbit order. The default Rust player uses oscillator voices. Browser samples and reverb stay in the studio. JSON retains the full editable score.

### 运行示例 / Run the examples

Run these commands in the extracted crate directory. The compiler takes a score, a one-based bar number and an output path. The headless player counts audio commands without using the system speakers.

```sh
cargo run --example compile_bar --features compiler -- Reflow.score.json 1 bar.mirx
cargo run --example play_bar --features mirvm -- bar.mirx
```

## 来源 / Credits

Third-party notices for Mirui, fonts and recordings are included under `assets/`. The instrument recordings are credited in `assets/Instruments-CC-BY.txt`. A source license for Reflow itself has not yet been selected.
