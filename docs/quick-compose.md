# 快编 · Quick compose

[打开在线工作室](https://benign.host/reflow/)，或打开离线包里的 `Reflow.html`，点底栏魔杖或按 **Q**。快编会循环当前小节。再按 **Q** 回到常规编辑，继续播放整首。

![Slipstream 的五行音块与快编工具栏](quick-compose.png)

## 从空白到一段鼓

1. 新建乐谱，按 **Q**，点 **节奏印章 → 四踩 → 应用**。
2. 再打开印章，选 **叠加新行 → 反拍军鼓**。试听满意后应用。
3. 再叠一行 **十六分**。把击打数减到 5，听它如何散布在 16 格里。点亮格子添加一击，再点一次消音。旋转会保留手调的节奏。更改格数或击打数会重新均分节奏。
4. 按 **V** 选中最后两个踩镲，按 **Q** 打开 **律动**。选 **选区**，把连击调到 ×3。只有改过的参数会写入音块。

**空格** 暂停或恢复试听，**Enter** 应用，**Esc** 放弃。每次应用和每一笔都可用 **⌘ / Ctrl + Z** 一次撤销。印章应用后，每格都能单独编辑。

## 换一条旋律

下载 [Slipstream.mirx](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Slipstream.mirx)，拖进工作室。听第二和第四小节最后一组踩镲。回到第一小节，选音符笔，在最下一行从低到高画一条曲线。横向扫谱时越往上音越高，竖向扫谱时越往右音越高。音高跟着当前和弦走。力度笔同理，底边短线显示每格力度。

打开 **变奏**，锁住音色，轮流听留白、跳跃、加花和狂野。每次都从原谱生成，和弦保持不变。锁定音高、节奏和音色后，力度仍可变化。

## Start with a beat

[Open the studio online](https://benign.host/reflow/) or launch `Reflow.html` from the offline edition. Choose **EN**. The wand or **Q** opens Quick compose and loops the current bar. Press **Q** again to resume song playback.

1. Start a new score. Select **Stamps → Four kicks → Apply**.
2. Open **Stamps** again. Choose **Add layer → Backbeat** and apply.
3. Add **Hi-hats**. Set **Hits** to 5 for five evenly distributed hits in 16 steps. Tap a cell to toggle it. Rotation preserves manual edits. Changing the step or hit count redistributes the hits.
4. Press **V**, select the last two hats, then press **Q**. Choose **Groove → Selection** and raise Ratchet to ×3. Only the controls you adjust will change.

Use **Space** to pause or resume a preview, **Enter** to apply, **Esc** to cancel and **⌘ / Ctrl + Z** to undo a stroke or an entire edit.

## Redraw a melody

Download [Slipstream.mirx](https://github.com/W-Mai/reflow/releases/download/v0.6.0/Slipstream.mirx) and drop it into the studio. Listen for double and triple hi-hat hits in bars 2 and 4. In bar 1, draw a curve across the bottom row with the melody brush. Pitch follows the current chord. Draw higher for a higher pitch, or farther right in a vertical scan. The velocity brush works the same way. Each short line shows one pad's velocity.

Open **Variations**, lock **Voice** and audition Sparse, Bounce, Fills and Wild. Each starts from the original bar and keeps the chord. With all three locks enabled you can still vary dynamics.

![Editing a custom beat on a phone](quick-phone.png)

## Rust 和 MirVM / Rust and MirVM

以下命令从源码生成示例，并用 MirVM 渲染为 WAV。
Run these commands from the repository to recreate the score and render a WAV with MirVM.

```sh
cargo run --locked --no-default-features --example quick_beat > Slipstream.rs
cargo run --locked --no-default-features --features compiler --example compile_bar -- Slipstream.rs all Slipstream.mirx
cargo run --locked --no-default-features --features render,mirvm --example play_bar -- Slipstream.mirx Slipstream.wav
```
