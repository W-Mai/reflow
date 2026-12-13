# Reflow 0.5.0 · 一张谱，两种光 / Day and Night

本地预览版。解压后用新版浏览器打开 **Reflow.html**，无需联网。首次打开时跟随系统明暗偏好。点太阳或月亮切换外观。浏览器允许本地存储时会记住选择。

悬停或长按图标可查看名称。点播放键旁的四角图标或按 **F** 进入专注模式。再点一次或按 **Esc** 返回。

## 连续写旋律

点 **新建**，然后点底栏琴键或按 **N**。试着连敲 `1 3 5 8`。换到 G 小和弦，再敲就会听到 G、Bb、D、G。数字表示当前和弦音阶里的级数，触控键下方写着实际音名。

- **1–8** 写音，**0** 休止，**-** 延长一格，**Z / X** 降升八度。点已有音块后，下一个音会写在这里，之后继续沿扫描方向插入。**I** 切换插入与覆盖。
- 在琴键面板粘贴 `1155665- | 4433221-`，竖线会在当前位置后插入小节，不覆盖后面的乐谱。空格播放，整次粘贴可一次撤销。
- **V** 进入多选，点选或滑过音块，再点乐器。按住 **Shift** 点击能保留原来的选择。**Shift + V** 选中本小节同音色的音块，**Cmd/Ctrl + A** 全选本小节。也能批量调音阶、音量或静音。**Esc** 返回声音面板。
- **拖动** 音块右上角的六点手柄换位。密集的小音块可在布局或琴键面板直接拖。拖到空隙会回到原位。交换保留原槽位的时长。
- 写旋律或多选时，播放会循环当前小节。回到声音面板即可连续演奏。

## 第一次演奏

1. 点 **零点偏移** 听贝斯和鼓。点 **停止**，选一块有声音的音块。手机上也可以用 **上一个音** 和 **下一个音**。
2. 点左上角带加号的纸张新建乐谱。在右下角先点并排的方块，再点上下排列的方块，然后播放。先听到一个 C，接着 C 和 G 同时响。换一个扫描方向，听听同一张谱有何不同。
3. 点小节号右侧带加号的双页图标复制当前小节。竖屏时在 **布局** 里操作。改几个音，用 **撤销** 回到上一步。
4. 点 **保存** 下载完整乐谱，稍后用 **打开** 恢复。竖屏时点向上箭头进入 **导出**，用 **JSON** 保存，用文件夹图标打开。

## 听听同一句旋律从 C 换到 G

用文件夹图标打开包里的 **C-to-G.json**。第一小节是 C4、E4、G4，第二小节是 G4、B4、D5。选中第二小节，点带下拉箭头的和弦名或按 **H**。点 **m**，再点两侧播放键对比。

- **替换** 保留 G4、B4、D5，之后的编辑按 G 小调走。
- **映射** 让音符跟随 G 小和弦，得到 G4、Bb4、D5。鼓组保持原样。

按 **Esc** 取消。确认后可一次撤销。上下方向键按级移动，按住 **Shift** 调半音。

## 使用导出的文件 / Files

把包里的 **Bar-2-G.mirx** 拖进工作室，或点文件夹打开。点播放循环听 G4、B4、D5，点 **↓ WAV** 下载声音。关闭试听，编辑中的乐谱不会改变。WAV、Rust 和 MIRX 只包含当前小节，按导出时的轮换顺序演奏。

Drop **Bar-2-G.mirx** into Reflow. Press Play to loop the second bar, or **↓ WAV** to save audio. The score stays intact. WAV, Rust and MIRX capture just one bar in its current orbit order.

| 文件 / File | 用途 / Use |
| --- | --- |
| Reflow.score.json | 完整可编辑乐谱 / The whole editable score |
| bar.wav | 立体声干声，直接播放 / Play or import into a DAW |
| bar.rs | 替换独立 SDK 的 `player/src/bar.rs` / In the separate SDK, replace `player/src/bar.rs` and run `cargo run -- --rust rust.wav` inside `player` |
| bar.mirx | 在注册了 Reflow 扩展的 MirVM 宿主中加载当前小节 / Load one bar in a MirVM host with ReflowApi |

## Enter a melody

Choose **New**, then tap the keyboard icon or press **N**. Type `1 3 5 8`. On a G minor bar those degrees play G, Bb, D and G.

- **1–8** enter notes, **0** adds a rest, **-** extends the note one unit, and **Z / X** shift the octave. Tap a pad to overwrite it on the next key, then keep inserting in scan order. **I** toggles insert and overwrite.
- Paste `1155665- | 4433221-` in the keyboard panel. Each barline inserts a new measure and keeps later bars intact. Play with Space or undo the whole paste in one step.
- **V** opens multi-select. Tap or swipe over pads, then choose an instrument. Shift-click to add to an existing selection. **Shift + V** matches the selected instrument. **Cmd/Ctrl + A** selects the current bar. Adjust pitch, gain and mute together. **Esc** returns to Sound.
- Drag the six-dot grip to swap sounds. In Layout or Melody, drag anywhere on the pad. Drop in a gap to return it. The timing of each slot stays put.
- Playback loops the active bar in Melody and multi-select. Switch back to Sound to hear the whole score.

## First session

Open **Reflow.html** in a current browser, then select **EN**. The studio works offline. It follows the system appearance until you click the sun or moon.

Hover or hold an icon for its name. Tap the four corners beside Play or press **F** for Focus mode. Tap again or press **Esc** to return.

1. Pick **After Hours**. Stop playback and tap a pad to play it. Use the bottom arrows to reach small pads on a phone.
2. Choose **New** (page with a plus sign), then the two side-by-side squares, the stacked squares, and **Play**. Hear one C, then C and G together. Turn the scan to change what plays first.
3. Use the overlapping pages beside the bar selector to copy the bar. In portrait mode, look in **Layout**. Try an edit and press **Undo**.
4. **Save** downloads the whole score. Use **Open** to restore it, or use the folder under **Export** in portrait mode. Choose **JSON** there to save.

Open **C-to-G.json** from the ZIP. Select bar 2 and press **H** or tap the current chord. Choose **m** and use the play buttons to compare the two versions. **Replace** keeps G4 B4 D5 for the new chord. **Remap** moves the third to Bb4. Press **Esc** to cancel. Undo restores the whole bar.

**Space** toggles playback. **[** and **]** step through pads. **T** changes theme. **Cmd/Ctrl + S** saves a score. **Cmd/Ctrl + O** opens one.
