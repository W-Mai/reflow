# 排练 · Reflow 0.6.0-dev.1

## 先听一次 C → G

1. 双击解压后的 **Reflow.html**，拖入 **C-to-G.rs**，按空格播放。第二小节会从 C、E、G 走到 G、B、D。
2. 打开 **C-to-G.rs**，把第一小节的 `Row` 改成 `Column`。保存文件，再拖回工作室。第一小节会变成齐奏，第二小节依然是分解和弦。
3. 按 **Q** 循环当前小节，试试印章、音符笔和律动。再按一次回到整曲。
4. 按 **⌘ / Ctrl + S** 保存整曲 RS。用导出菜单取出当前小节，或生成含源码的 MIRX。按住 **Alt / Option** 拖入 MIRX 可单独试听和下载 WAV。

**C-to-G.mirx** 包含原版两个小节，**Bar-2-G.mirx** 只取第二小节。工作室只读取当前格式的 `reflow::song!` 声明和带源码的 Reflow MIRX。再次保存会统一格式，注释不保留。

## Hear the change

Open **Reflow.html**, drop in **C-to-G.rs** and press Space. Change the first `Row` to `Column` in a text editor, save and drop the file back in. The first bar now plays as a chord while the second still plays three separate notes.

Press **Q** to loop one bar and try Quick compose. Press it again to return to the whole song. **⌘ / Ctrl + S** saves a full RS. Use Export for one bar or for a playable MIRX with source. **Alt/Option**-drop a MIRX to listen and save the mix as a WAV.

**C-to-G.mirx** contains both original bars. **Bar-2-G.mirx** plays G alone. The studio reads only current `reflow::song!` declarations and current Reflow MIRX files with source. Saving normalizes formatting and omits comments.
