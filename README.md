<h1 align="center">
  <a href="https://benign.host/reflow/"><img src="docs/logo.svg" width="112" alt="在线演奏《排练》"></a><br>
  排练 <sub><sup>Reflow</sup></sub>
</h1>

**[▶ 在线演奏](https://benign.host/reflow/)** · [下载 0.6.0 离线版](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Offline.zip) · [看 33 秒实录](https://benign.host/reflow/preview.mp4) · [发行说明](https://github.com/W-Mai/reflow/releases/tag/v0.6.0) · [English](README.en.md)

把界面当乐谱。音块的边缘决定何时起音，沿扫描方向的长度决定它占几拍。把一行变成一列，就能把旋律变成和弦。

**从四小节开始改编。** 下载 [Slipstream.mirx](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Slipstream.mirx)，拖进工作室。按 **Q** 循环当前小节，选音符笔，在最下一行画一条新旋律。[查看快编指南](docs/quick-compose.md)

[五首可编辑鼓曲](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Drums.zip) · [鼓曲连听](https://benign.host/reflow/audio/drums.mp3) · [原版四首连听](https://benign.host/reflow/audio/reflow.mp3) · [十四首原声带](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-Soundtrack.zip) · [Rust SDK](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Reflow-0.6.0-SDK.zip)

<p align="center"><a href="https://crates.io/crates/mirui-reflow/0.6.0"><strong>mirui-reflow 0.6.0</strong></a> · <a href="https://docs.rs/mirui-reflow/0.6.0/reflow/">docs.rs</a> · <a href="examples/first_song.rs">Rust 示例</a></p>

[两小节 Rust 乐谱](docs/C-to-G.rs) · [上手指南](docs/release-0.6.0.md) · [Rust 与 MirVM 接入](CRATE.md) · [手机版](docs/studio-phone.png) · [13 秒操作实录](docs/controls.mp4) · [专注模式](docs/studio-focus.png)

![《鬼手》的四行鼓谱和五首可编辑的鼓曲](docs/drums.png)

**开始演奏**　[打开在线工作室](https://benign.host/reflow/)，或解压离线包后打开 `Reflow.html`。点 **碎帧**，听第 5 小节突然切入半速律动，第 9 小节再冲回双倍密度。也可以点 **新建**，从一个音开始。

鼠标停在图标上，或在触屏上长按，就能看到名称。点播放键旁的四角图标或按 **F** 进入专注模式，按 **Esc** 返回。点太阳或月亮切换外观，也可以按 **T**。桌面按 **[** 或 **]** 逐个试听音块，竖屏用底部的左右箭头。

**社区版 Mirui**　·　**十四种音色**　·　**十四首可编辑乐谱**　·　**简体中文 / English**

## 选一首，改一个小节

点顶部的书架图标 **示例**，再点曲名即播放。第一页是五首鼓曲，点 **1 / 3** 翻到《渡灯》等五首，再翻一页是最早的四首。每首 8 至 16 小节，桌面点数字跳转，竖屏用小节号两侧的箭头翻页。试试修改第 5 小节，等同一段旋律再出现，听听它有什么不同。点 **EN** 切到英文，浏览器会在允许本地存储时记住选择。

| 试听 | 风格 | 速度 | 听点 |
| --- | --- | --- | --- |
| [鬼手](docs/audio/palm-trick.mp3) | 放克鼓 | 106 BPM | 底鼓抢拍，军鼓在重音的空隙里塞入幽灵音 |
| [碎帧](docs/audio/frame-skip.mp3) | 丛林碎拍 | 172 BPM | 半速段后切回急拍，第 11 小节变三连音 |
| [后巷巡游](docs/audio/back-alley.mp3) | 拉丁打击乐 | 116 BPM | 边击敲出三二节奏型，第 5 小节通鼓在十六分音符上穿插三连音 |
| [七号引擎](docs/audio/v-seven.mp3) | 七拍双踩 | 154 BPM | 重音在 2＋2＋3 和 3＋2＋2 间翻转，第 5 小节底鼓每拍踩三下中的两下 |
| [狮醒](docs/audio/lionheart.mp3) | 醒狮鼓 | 120 BPM | 第 9 至 11 小节两拍内连敲 10、12、14 下，下一小节一击收住 |
| [渡灯](docs/audio/lanterns.mp3) | 中国风 | 82 BPM | 五声音阶起句，弦乐接答，第 8 小节用八颗筝音引出高八度再现 |
| [潮汐邮局](docs/audio/sea-mail.mp3) | 波萨诺瓦 | 112 BPM | 尼龙弦在拍子之间切入，低音在根音和五度间交替 |
| [蓝调末班](docs/audio/last-train.mp3) | 摇摆蓝调 | 126 BPM | 降 B 调十二小节，钢琴和电吉他轮流回应行走贝斯 |
| [第五盏灯](docs/audio/fifth-light.mp3) | 室内乐 | 118 BPM | 五拍拆成三加二，弦乐和钢琴轮换主角 |
| [夜航信号](docs/audio/nightflight.mp3) | 合成器浪潮 | 124 BPM | 八度贝斯和电钢琴层层叠加，桥段撤掉鼓组再回到主旋律 |
| [雪落回廊](https://benign.host/reflow/audio/snowfall.mp3) | 古典 | 102 BPM | 钢琴旋律上行，大提琴低音下行，三拍子里一句一答 |
| [失重来信](https://benign.host/reflow/audio/weightless.mp3) | 流行 | 94 BPM | 电钢琴唱主旋律，尼龙弦分解和弦，弦乐轻轻托底 |
| [越过红线](https://benign.host/reflow/audio/redline.mp3) | 摇滚 | 136 BPM | 两组过载吉他弹五度，军鼓在第四、第八小节加花 |
| [零点偏移](https://benign.host/reflow/audio/after-hours.mp3) | Funk | 108 BPM | 贝斯的十六分切分与轻重音，穿过电钢琴的反拍和弦 |

前十首试听由整曲 MIRX 渲染，后四首录自浏览器演奏。打开离线版，所有声部都可以逐音编辑。桌面在小节条右侧复制或删除小节，竖屏在 **布局** 里操作，每份乐谱最多 16 小节。编辑音高、静音或音量仅影响当前小节。速度、拍数、间距和扫描方向作用于整首。

## 首调与固定调

点和弦旁的 **CDE** 或按 **L**，切换音名、固定调或首调。可以用唱名或数字读谱。比如在《渡灯》的 **D** 调里，同一个 D4 在固定调下是 **Re4**，首调下是 **Do4**。点面板外或按 **Esc** 收起。

- **固定调** 始终以 C 为 Do。**首调 → 全曲** 使用曲目主音，自建谱默认取第一小节的根音。小调用主音作 Do。
- **随和弦** 让 Do 跟随当前小节根音。也可以直接点选 12 个音中的一个来固定 Do。
- 数字 `1` 表示第 4 八度的 Do，`1'` 高一组，`1,` 低一组。升降号写在前面，如 `#4` 和 `b3`。

显示偏好保存在本机，不改变声音、和弦、导出文件或输入规则。琴键上方的 **1–8** 是和弦级数快捷键，下方显示实际发音的读法。

## 连续写旋律

点 **新建**，然后点底栏琴键或按 **N**。试着连敲 `1 3 5 8`。换到 G 小和弦，再敲就会听到 G、Bb、D、G。

- **1–8** 写音，**0** 休止，**-** 延长一格，**Z / X** 降升八度。点已有音块后，下一个音会写在这里，之后继续沿扫描方向插入。**I** 切换插入与覆盖。
- 在琴键面板粘贴 `1155665- | 4433221-`，竖线会在当前位置后插入小节，不覆盖后面的乐谱。空格播放，整次粘贴可一次撤销。
- **V** 进入多选，点选或滑过音块，再点乐器。按住 **Shift** 点击能保留原来的选择。**Shift + V** 选中本小节同音色的音块，**Cmd/Ctrl + A** 全选本小节。也能批量调音阶、音量或静音。**Esc** 返回声音面板。
- **B** 或多选栏的虚线框启动一次框选。反向拖也可以，按住 **Shift** 追加选择。直接拖已选的任意一块，整组随手移动。目标处的音块补回空位，槽位时长不变。没有足够位置时整组回弹。
- **Cmd/Ctrl + C、V** 复制、粘贴选区。手机用多选栏的双页和剪贴板图标。副本插在目标选区之后，保留音高、音量、音色、静音、相对大小和选中的嵌套关系。跨小节粘贴也保留实际音高。移动和粘贴均可一次撤销。
- **拖动** 音块右上角的六点手柄换位。密集的小音块可在布局或琴键面板直接拖。拖到空隙会回到原位。交换保留原槽位的时长。
- 写旋律或多选时，播放会循环当前小节。回到声音面板即可连续演奏。

[框选、整组移动和 MIRX 回读](docs/groups.mp4) · [看 14 秒带声音的操作演示](docs/editing.mp4)

## 同一句旋律，换一个和弦

[看 17 秒实录](docs/chords.mp4) · [打开两小节示例](docs/C-to-G.rs) · [手机界面](docs/chords-phone.png)

写好第一小节，点小节条右侧带加号的双页图标。副本沿用原和弦。点带下拉箭头的和弦名或按 **H**，选新根音和和弦类型。确认前，点两侧的播放键对比同一小节。点叉号或按 **Esc** 取消。

![第二小节从 C 换到 G，分别试听替换和映射](docs/chords.png)

| 第二小节的基底 | 替换，保留音高 | 映射，保留级数 |
| --- | --- | --- |
| C → G | C4 E4 G4 | G4 B4 D5 |
| C → Gm | C4 E4 G4 | G4 Bb4 D5 |

两种选择只改当前小节，可一次撤销。替换后，后续编辑按新和弦走。映射时，贝斯、旋律和静音的有调音块跟随和弦移动，鼓组、节奏和音量保持原样。切到七和弦时会映射已有的七级音，音块数量保持不变。

每小节可以选 12 个根音和 8 种和弦。大三与大七使用大调音阶，小三与小七使用自然小调，属七使用混合利底亚，减三与半减七使用洛克里亚，增三使用升五级的大调音阶。超出 C1 到 C7 的音按八度折回。

## 十四种音色

钢琴、尼龙弦、电贝斯、大提琴和过载电吉他使用实录单音及音色处理。筝、电钢琴和七件打击乐由 Rust 合成。点底栏音符或架子鼓图标切换音色组，支持多选替换。鼓组有底鼓 K、军鼓 S、踩镲 H、通鼓 T1–T4（由高到低）、边击 R、拍手 C 和吊镲 X。浏览器通过 Mirui 的 [AudioSink](src/output.rs) 安排各音的起奏与释放，并加入立体声混响。全部采样与合成代码内嵌在单个 HTML 中。

单音采样选自 N. P. Brosowsky 汇编的 [tonejs-instruments](https://github.com/nbrosowsky/tonejs-instruments)，按 [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) 使用，经过裁切、混合声道、重采样和电平调整。详见[作者和改动说明](assets/Instruments-CC-BY.txt)。

## 用四次点击写第一小节

先用一个音块写旋律，再把后半句拆成和弦。

1. 点左上角带加号的纸张 **新建**，得到一个钢琴音 C4。
2. 点右下角并排的两个方块 **拆成旋律**。右边的新音块会自动选中。
3. 点右边音块外圈四点钟方向的 **E**，听它变成 E4。竖屏可在音高旁点两次 **+**。
4. 点上下排列的两个方块 **叠成和弦**，E4 下方会多出高七个半音的 B4。

按空格。向右扫描时，先响 C4，接着 E4 和 B4 一起响。点 **向右扫描** 切到向下扫描，C4 和 E4 就会同时起音，然后 B4 加入。试着切回去，听同一个布局的四种读法。

![暗色模式下播放零点偏移](docs/studio-dark.png)

## 读图和演奏

- **音高**。外圈像钟面，当前和弦的根音在正上方，和弦音有高亮，顺时针一格升一个半音。选中足够大的音块后，点外圈的音名就能换音。小音块用亮点标记音名。上下拖动能跨越八度，每高一个八度多一瓣。C4 有六瓣，C5 有七瓣。
- **音量**。向右拖，花瓣张开，声音变响。向左拖到零，花瓣收成圆环。音量滑杆也能精调。一次拖动只记一次撤销。
- **音色**。换一个乐器，观察轮廓和余光。图案按音色、音高、音量和时长绘制。亮度提示余音，曲线是读谱符号。K、S、H 分别代表底鼓、军鼓和踩镲。
- **试听与静音**。点音块中心可以反复试听。静音只影响循环演奏，保留音块的时间位置。按 M 或点扬声器图标切换。
- **布局**。切换到这个面板，再把音块拖到另一个上交换声音。**行列互换** 改变当前组的排列方向。**每轮换位** 让本组每小节轮换一次顺序。

上下拖动、音高加减和上下方向键按音阶移动，Shift 加上下方向键微调半音，左右各调 5% 音量。空格播放或停止，Cmd/Ctrl + Z 撤销，Cmd/Ctrl + Shift + Z 重做。最多回退 64 步。

## 保留作品

**改曲名**　点曲名旁的铅笔或按 **F2**，输入 1 至 64 个字符。回车确认，Esc 取消。改名可以撤销，切换语言会保留自定义名称。RS 和 MIRX 都会保留曲名。给示例改名只影响当前副本。

**保存** 或 Cmd/Ctrl + S 下载整曲 `.rs`，包含每轮换位规则。用 **打开** 或拖入文件恢复。浏览器允许本地存储时会自动恢复最近的编辑。换电脑或移动网页文件前，建议先保存乐谱。

| 导出 | 怎么用 |
| --- | --- |
| **整曲 RS** | 在文本编辑器里修改 `reflow::song!` 声明。把第一小节的 `Row` 换成 `Column`，拖回工作室听听齐奏。 |
| **小节 RS** | `bar.rs` 只保存当前小节这一轮的排列。可独立打开，也可编译成 Rust 模块。 |
| **整曲 MIRX** | `song.mirx` 从第一小节开始，保存整首乐谱和一轮演奏。选中哪个小节都可以导出。 |
| **小节 MIRX** | `bar.mirx` 保存当前小节和这一轮的排列。 |
| **WAV** | 下载当前小节的立体声音频，双击听或拖进编曲软件。 |

把 RS 或 MIRX 拖回工作室或用文件夹打开，继续编辑和弦、静音音符和轮换规则。撤销可恢复原作。RS 只读取乐谱声明，保存时会统一格式并移除注释。用 SDK 渲染整曲时，在 `player` 中运行 `cargo run --locked -- C-to-G.rs full.wav`。

**只想听一遍或下载整曲音频？** 按住 Alt / Option 拖入 `song.mirx`，在试听窗里点 **WAV**。导出的干声保留跨小节的尾音，只在整曲末尾淡出。

[SDK 与宿主接入](CRATE.md) · [Rust 实际导出](tests/fixtures/bar.rs) · [WAV 渲染器示例](examples/play_bar/main.rs) · [从 RS 编译整曲或小节](examples/compile_bar.rs)

## 从 crates.io 生成第一首曲子

包名是 [`mirui-reflow`](https://crates.io/crates/mirui-reflow/0.6.0)，代码里用 `reflow`。下面的示例启用 `compiler`（包含 MirVM）和 `render`，无需窗口或音频设备。

```sh
cargo new --bin reflow-demo
cd reflow-demo
cargo add mirui-reflow@=0.6.0 --rename reflow --no-default-features --features compiler,render
```

把 [first_song.rs](examples/first_song.rs) 的内容复制到 `src/main.rs`，运行 `cargo run`。程序会写出 `song.rs`、`song.mirx` 和 `song.wav`，并核对两条渲染路径的音符时间和音频数据。

```text
2 bars · 6 notes · 108 BPM · 142222 frames · Rust and MirVM match
```

[API 文档](https://docs.rs/mirui-reflow/0.6.0/reflow/) · [功能开关与实时播放](CRATE.md)

## 在自己的 Mirui 应用中演奏

实时宿主还需要直接依赖 `mirui`。配置见[库接入指南](CRATE.md)。

宿主安装默认控件、系统、时钟和 `AudioPlugin` 后，调用一次 `let clock = reflow::music::install(&mut app);`。将下面的组合挂到根节点，并在用户交互时调用 `clock.start()`。

```rust
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text};
use reflow::music::{Measure, Voice};

#[compose]
fn interval() {
    ui! {
        Row (frame: (360, 80), align: AlignItems::Stretch) [
            Measure,
        ] {
            Button ("One", width: 120) [
                Voice::note(60),
            ]
            Spacer ()
            Text ("Two", width: 120) [
                Voice::note(67),
            ]
        }
    };
}
```

每个应用使用一个 `Measure`。演奏系统通过 `Outputs<LayoutGeometry>` 取出它和下属音符的可见范围。用 `clock.configure(120, 3, Direction::Right)` 设置每分钟 120 拍、每小节三拍。上例中两个音各占 500 毫秒，中间留出 500 毫秒。改成 `Direction::Down` 就能听到持续 1500 毫秒的和弦。

[演奏系统](src/music.rs) · [递归组合](src/board.rs) · [谱面与编辑](src/score.rs) · [图案和音名环](src/print.rs) · [测试](tests/instrument.rs)

## 本地构建

使用支持 2024 edition 的 Rust、Python 3 和 POSIX shell。首次构建先安装 WebAssembly 目标与匹配的命令行工具。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo test --locked --all-features
./build.sh
```

双击 `target/reflow.html` 即可演奏。字体、采样、代码和第三方署名都在这个文件里。

运行 `python3 tools/release.py` 会重新构建并生成 `dist/pages/` 静态站点和 `dist/releases/` 离线包、原声包、实录及 SHA-256 校验文件。整个打包过程在本地完成。

在干净工作区运行 `python3 tools/sdk.py bar.mirx`，可将本地 crate、路径依赖示例和 MIRX 文件打包到 `dist/0.6.0/sdk/`。可一次传入多个不同文件名的模块。

仓库已包含处理过的采样。需要重建时，准备好 NumPy、curl 和 FFmpeg，运行 `python3 tools/pack.py`。

网页使用社区版 Mirui 0.61.2 的 WebCanvas 和 WebAudio，字体使用 Geist MIRX 和 Noto Sans SC 中文子集。授权文件随 [assets](assets) 保留。新增汉字时，安装 Python 的 fonttools 后，用 `python3 tools/subset.py <字体文件路径>` 重新生成子集。当前字源为 @fontsource/noto-sans-sc 的 `noto-sans-sc-chinese-simplified-500-normal.woff`。

Reflow 源码可选 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 许可。采样和字体保留各自的授权，见 [assets](assets)。
