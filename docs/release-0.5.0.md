# Reflow 0.5.0 · 一张谱，两种光 / Day and Night

本地预览版。解压后用新版浏览器打开 **Reflow.html**，无需联网。首次打开时跟随系统明暗偏好。点顶部的 **亮色** 或 **暗色** 切换。浏览器允许本地存储时会记住选择。

## 第一次演奏

1. 点 **零点偏移** 听贝斯和鼓。点 **停止**，选一块有声音的音块。手机上也可以用 **上一个音** 和 **下一个音**。
2. 点 **新建 → 拆成旋律 → 叠成和弦**，再点 **播放**。先听到一个 C，接着 C 和 G 同时响。换一个扫描方向，听听同一张谱有何不同。
3. 点小节旁的 **+** 复制当前小节。改几个音，用 **撤销** 回到上一步。
4. 点 **保存** 下载完整乐谱，稍后用 **打开** 恢复。竖屏时在 **导出 → 打开乐谱** 里找回文件。

## Files

| 文件 / File | 用途 / Use |
| --- | --- |
| Reflow.score.json | 完整可编辑乐谱 / The whole editable score |
| bar.rs | 在 Mirui 0.61.2 应用中嵌入当前小节 / Embed one bar as Rust |
| bar.mirx | 在注册了 Reflow 扩展的 MirVM 宿主中加载当前小节 / Load one bar in a MirVM host with ReflowApi |

## First session

Open **Reflow.html** in a current browser, then select **EN**. The studio works offline. It follows the system appearance until you choose **Light** or **Dark**.

1. Pick **After Hours**. Stop playback and tap a pad to play it. Use **Prev** and **Next** to reach small pads on a phone.
2. Choose **New → Melody → Chord → Play**. Hear one C, then C and G together. Turn the scan to change what plays first.
3. Use **+** beside the bar selector to copy the bar. Try an edit and press **Undo**.
4. **Save** downloads the whole score. Use **Open** to restore it, or **Export → Open score** in portrait mode.

**Space** toggles playback. **[** and **]** step through pads. **T** changes theme. **Cmd/Ctrl + S** saves a score. **Cmd/Ctrl + O** opens one.
