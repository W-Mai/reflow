# Reflow 0.5.0 · 一张谱，两种光 / Day and Night

本地预览版。解压后用新版浏览器打开 **Reflow.html**，无需联网。首次打开时跟随系统明暗偏好。点太阳或月亮切换外观。浏览器允许本地存储时会记住选择。

悬停或长按图标可查看名称。点播放键旁的四角图标或按 **F** 进入专注模式。再点一次或按 **Esc** 返回。

## 鼓组 / Drums

书架第一页的五首鼓曲可逐击编辑。点 **鬼手** 试试放克幽灵音，点 **碎帧** 听半速切换。**后巷巡游** 把三连音叠在十六分音符上，**七号引擎** 在七拍里踩双鼓，**狮醒** 在第 11 小节用两拍敲出十四连击。点底栏音符或架子鼓图标切换音色组，多选也可以换鼓。

The first shelf holds **Palm Trick**, **Frame Skip**, **Back Alley**, **V Seven** and **Lionheart**. Try the fourteen-stroke roll in bar 11 of **Lionheart**. Tap the drum kit beside the notes icon to access the seven percussion voices in Sound or multi-select.

## 新曲 / New songs

点 **渡灯**，从第 8 小节听筝的刮奏如何接入下一句。书架第二页还有 **潮汐邮局**、**蓝调末班**、**第五盏灯** 和 **夜航信号**。点 **2 / 3** 找回原来的四首。点铅笔或按 **F2** 重命名，支持撤销。JSON 和 MIRX 都保留曲名。

In **Lanterns**, listen for the zither sweep at the end of bar 8. The second page also includes **Sea Mail**, **Last Train**, **Fifth Light** and **Nightflight**. Tap **2 / 3** for the original four. Use the pencil or **F2** to rename your copy. Undo works, and JSON and MIRX keep the title.

## 首调与固定调

点和弦旁的 **CDE** 或按 **L**，切换音名、固定调或首调。可以用唱名或数字读谱。比如在《渡灯》的 **D** 调里，同一个 D4 在固定调下是 **Re4**，首调下是 **Do4**。点面板外或按 **Esc** 收起。

- **固定调** 始终以 C 为 Do。**首调 → 全曲** 使用曲目主音，自建谱默认取第一小节的根音。小调用主音作 Do。
- **随和弦** 让 Do 跟随当前小节根音。也可以直接点选 12 个音中的一个来固定 Do。
- 数字 `1` 表示第 4 八度的 Do，`1'` 高一组，`1,` 低一组。升降号写在前面，如 `#4` 和 `b3`。

显示偏好保存在本机，不改变声音、和弦、导出文件或输入规则。琴键上方的 **1–8** 是和弦级数快捷键，下方显示实际发音的读法。

## Fixed and movable Do

Tap **CDE** beside the chord or press **L** to choose Letters, Fixed Do or Movable Do. Choose syllables or numbers. In *Lanterns*, D4 reads **Re4** with Fixed Do and **Do4** with Movable Do set to Song. Tap outside or press **Esc** to close.

- **Fixed Do** keeps Do on C. **Movable Do → Song** uses the piece’s tonic, including in minor keys. Custom scores start with the root of the first bar.
- **Chord** follows the current bar’s root. Pick any of the twelve pitches to pin Do yourself.
- In number mode, `1` is Do in octave 4. Read `1'` an octave higher and `1,` an octave lower. Accidentals come first, as in `#4` and `b3`.

The browser remembers your choice locally. Audio, chords, exports and input stay the same. The top row of **1–8** shortcuts follows the chord scale. The labels underneath show the resulting notes.

## 连续写旋律

点 **新建**，然后点底栏琴键或按 **N**。试着连敲 `1 3 5 8`。换到 G 小和弦，再敲就会听到 G、Bb、D、G。

- **1–8** 写音，**0** 休止，**-** 延长一格，**Z / X** 降升八度。点已有音块后，下一个音会写在这里，之后继续沿扫描方向插入。**I** 切换插入与覆盖。
- 在琴键面板粘贴 `1155665- | 4433221-`，竖线会在当前位置后插入小节，不覆盖后面的乐谱。空格播放，整次粘贴可一次撤销。
- **V** 进入多选，点选或滑过音块，再点乐器。按住 **Shift** 点击能保留原来的选择。**Shift + V** 选中本小节同音色的音块，**Cmd/Ctrl + A** 全选本小节。也能批量调音阶、音量或静音。**Esc** 返回声音面板。
- **B** 或多选栏的虚线框启动一次框选。反向拖也可以，按住 **Shift** 追加选择。直接拖已选的任意一块，整组随手移动。目标处的音块补回空位，槽位时长不变。没有足够位置时整组回弹。
- **Cmd/Ctrl + C、V** 复制、粘贴选区。手机用多选栏的双页和剪贴板图标。副本插在目标选区之后，保留音高、音量、音色、静音、相对大小和选中的嵌套关系。跨小节粘贴也保留实际音高。移动和粘贴均可一次撤销。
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

把包里的 **C-to-G.mirx** 拖进工作室，点播放，听第一小节的 C 转到第二小节的 G。选中第 2 小节，打开导出面板。选 **整曲 MIRX** 保存两小节，选 **小节 MIRX** 只保存 G。包里的 **Bar-2-G.mirx** 就是这个小节。

拖回任一文件可继续编辑，撤销可恢复原谱。按住 Alt / Option 拖入只试听，点试听窗的 **WAV** 就能下载听到的版本。

Drop **C-to-G.mirx** into Reflow and play the change from C to G. Select bar 2 and open Export. **Song MIRX** keeps both bars. **Bar MIRX** saves just G, as in **Bar-2-G.mirx**. Drop either file to edit, or Alt/Option-drop to preview and download a WAV. Undo brings back the previous project.

| 文件 / File | 用途 / Use |
| --- | --- |
| Reflow.score.json | 完整可编辑乐谱 / The whole editable score |
| bar.wav | 立体声干声，直接播放 / Play or import into a DAW |
| bar.rs | 替换独立 SDK 的 `player/src/bar.rs` / In the separate SDK, replace `player/src/bar.rs` and run `cargo run -- --rust rust.wav` inside `player` |
| song.mirx | 整曲，含各小节和弦、静音音符与轮换规则 / All bars, chords, muted notes and orbit rules |
| bar.mirx | 在注册了 Reflow 扩展的 MirVM 宿主中加载当前小节 / Load one bar in a MirVM host with ReflowApi |

## Enter a melody

Choose **New**, then tap the keyboard icon or press **N**. Type `1 3 5 8`. On a G minor bar those degrees play G, Bb, D and G.

- **1–8** enter notes, **0** adds a rest, **-** extends the note one unit, and **Z / X** shift the octave. Tap a pad to overwrite it on the next key, then keep inserting in scan order. **I** toggles insert and overwrite.
- Paste `1155665- | 4433221-` in the keyboard panel. Each barline inserts a new measure and keeps later bars intact. Play with Space or undo the whole paste in one step.
- **V** opens multi-select. Tap or swipe over pads, then choose an instrument. Shift-click to add to an existing selection. **Shift + V** matches the selected instrument. **Cmd/Ctrl + A** selects the current bar. Adjust pitch, gain and mute together. **Esc** returns to Sound.
- Press **B** or tap the dashed rectangle in multi-select, then drag a box in either direction. Hold **Shift** to add to a selection. Drag any selected pad to move the group. Displaced pads fill the vacated slots and slot lengths stay put. An incomplete fit snaps the whole group back.
- **Cmd/Ctrl + C** copies the selection. **Cmd/Ctrl + V** inserts a copy after the target selection. On touch screens, use the two-page and clipboard icons in multi-select. Copies keep absolute pitches, voices, gains, rests, relative weights and selected subgroups, even across bars. Undo each move or paste in one step.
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
