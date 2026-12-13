//! The visible language belongs to the instrument, never to a saved score.
use crate::{
    editor::{EditorHandle, HINT},
    music::Instrument,
};
pub fn pair(d: &EditorHandle, (zh, en): (&'static str, &'static str)) -> &'static str {
    if d.english() { en } else { zh }
}
pub fn name(d: &EditorHandle, inst: Instrument) -> &'static str {
    if d.english() {
        inst.name()
    } else {
        [
            "柔钢琴",
            "尼龙弦",
            "电钢琴",
            "贝斯",
            "弦乐",
            "电吉他",
            "底鼓",
            "军鼓",
            "Hi-Hat",
            "筝",
            "通鼓",
            "边击",
            "拍手",
            "强音钹",
        ][inst as usize]
    }
}
pub fn tr(d: &EditorHandle, zh: &'static str) -> &'static str {
    if !d.english() {
        return zh;
    }
    match zh {
        "插入 / 覆盖" => "Insert / Overwrite",
        "覆盖 / 插入" => "Overwrite / Insert",
        "请用 0-8 写音，- 延长，| 分节" => {
            "Use 0-8 for notes, - to hold and | for a new bar"
        }
        "关闭" => "Close",
        "音高显示" => "Note labels",
        "音高显示 L" => "Note labels L",
        "音名" => "Letters",
        "固定调" => "Fixed Do",
        "首调" => "Movable Do",
        "全曲" => "Song",
        "随和弦" => "Chord",
        "重命名 F2" => "Rename F2",
        "快编 Q" => "Quick edit Q",
        "鼓组" => "Drum kit",
        "旋律乐器" => "Instruments",
        "切换曲目" => "More songs",
        "请输入 1 至 64 个字符的曲名" => "Enter 1 to 64 characters",
        "框选 B" => "Box select B",
        "复制音块" => "Copy pads",
        "粘贴音块" => "Paste pads",
        "已复制音块" => "Pads copied",
        "请先复制音块" => "Copy pads first",
        "整组选区放不下，已归位" => "The selection won't fit. Pads returned.",
        "休止" => "Rest",
        "低八度 Z" => "Octave down Z",
        "高八度 X" => "Octave up X",
        "延长一格" => "Hold +1",
        "全选本小节" => "Select bar",
        "选同音色" => "Same voice",
        "清空选择" => "Deselect all",
        "减小音量" => "Volume down",
        "增大音量" => "Volume up",
        "写旋律 1-8" => "Melody 1-8",
        "多选 / 滑选" => "Multi-select",
        "小节和弦" => "Bar chord",
        "大三和弦" => "Major",
        "小三和弦" => "Minor",
        "属七和弦" => "Dominant 7",
        "大七和弦" => "Major 7",
        "小七和弦" => "Minor 7",
        "减三和弦" => "Diminished",
        "增三和弦" => "Augmented",
        "半减七和弦" => "Half-diminished",
        "试听原音" => "Hear original",
        "试听映射" => "Hear remap",
        "确认更改" => "Apply chord",
        "取消" => "Cancel",
        "替换" => "Replace",
        "映射" => "Remap",
        "保留现有音高" => "Keep pitches",
        "音符跟随新和弦" => "Follow new chord",
        "无旋律音" => "No pitched notes",
        "和弦设置有误" => "Invalid chord settings",
        "新建" => "New score",
        "专注演奏" => "Focus",
        "退出专注" => "Exit focus",
        "每小节拍数" => "Beats per bar",
        "速度" => "Tempo",
        "上一个音" => "Previous pad",
        "下一个音" => "Next pad",
        "下一小节" => "Next bar",
        "上一小节" => "Previous bar",
        "保存整首" => "Save score",
        "导出当前小节 MIRX" => "Export current bar as MIRX",
        "导出整首 MIRX" => "Export whole song as MIRX",
        "整曲 MIRX" => "Song MIRX",
        "小节 MIRX" => "Bar MIRX",
        "正在导出整曲" => "Exporting song",
        "整曲导出失败，请检查乐谱" => "Song export failed. Check the score.",
        "导出本小节音频" => "Export bar audio",
        "把源码放入 SDK 的 player/src/bar.rs" => "Put the source in SDK player/src/bar.rs",
        "拖入 MIRX 编辑，Alt 拖入试听" => "Drop to edit, Alt-drop to preview",
        "旧 MIRX 已还原，和弦暂用 C，空位已静音" => {
            "Legacy MIRX restored in C with muted spacers"
        }
        "无法试听，请用排练导出的 MIRX" => "Choose a Reflow MIRX to preview",
        "正在生成音频" => "Rendering audio",
        "我的乐谱" => "My score",
        "1-8 写音   0 休止   - 延长   Z/X 八度   /   N 粘贴数字谱，用 | 分节" => {
            "1-8 Notes    0 Rest    - Hold    Z/X Octave    /    N then paste digits with | between bars"
        }
        "B 框选   V 滑选   Shift+V 同音色   /   拖选区移动   /   Ctrl 或 Cmd + C、V 复制粘贴" => {
            "B Box    V Sweep    Shift+V Same voice    /    Drag selection to move    /    Ctrl or Cmd + C / V"
        }
        "琴键写音，0 休止，箭头延长" => "Keys add notes. 0 rests. Arrow holds.",
        "上下调音高，左右调音量" => "Drag vertically for pitch, sideways for volume.",
        "框选后拖动，或复制粘贴" => "Box-select to move or copy pads.",
        "拖六点手柄交换，长按图标看名称" => {
            "Drag grips to swap. Hold icons for tips."
        }
        "打开 JSON / MIRX" => "Open JSON / MIRX",
        "删除音块" => "Delete pad",
        "亮色" => "Light",
        "暗色" => "Dark",
        "小节" => "Bar",
        "导出" => "Export",
        "拆成旋律" => "Melody",
        "叠成和弦" => "Chord",
        "已请求下载，请查看浏览器下载列表" => {
            "Check your browser downloads for the file."
        }
        "导出失败，请尝试更简单的小节" => {
            "Could not export this bar. Try a simpler layout."
        }
        "示例" => "Demos",
        "撤销" => "Undo",
        "重做" => "Redo",
        "保存" => "Save",
        "播放" => "Play",
        "停止" => "Stop",
        "向右扫描" => "Scan right",
        "向下扫描" => "Scan down",
        "向左扫描" => "Scan left",
        "向上扫描" => "Scan up",
        "声音" => "Sound",
        "读图" => "Guide",
        "布局" => "Layout",
        "静音" => "Mute",
        "取消静音" => "Unmute",
        "音高" => "Pitch",
        "导出 Rust" => "Export Rust",
        "大小" => "Size",
        "间距" => "Gap",
        "行列互换" => "Flip group",
        "每轮换位" => "Orbit",
        "复制小节" => "Fork bar",
        "删小节" => "Drop bar",
        "分组过深或音块过多" => "Too many pads or nested groups",
        "音块编号或大小有误" => "Invalid pad ID or size",
        "声音参数有误" => "Invalid sound settings",
        "每组至少需要两个音块" => "Every group needs two or more pads",
        "文件过大" => "This file is too large",
        "无法识别乐谱格式" => "Unrecognized score format",
        "乐谱设置有误" => "Invalid score settings",
        "最多支持十六小节" => "A score can have up to 16 bars",
        "空间不足，请调小间距或切换行列" => {
            "Out of room. Reduce the gap or flip the group."
        }
        "请先选中音块" => "Select a pad first",
        "请先拆分音块" => "Split the pad first",
        "请拖到另一个音块上" => "Drop on another pad",
        "无法打开文件，请检查格式及大小" => {
            "Could not open file. Check its format and size."
        }
        "已打开乐谱，撤销可恢复上一个作品" => {
            "Score loaded. Undo to restore your previous work."
        }
        HINT => {
            "Tap to listen. Drag vertically for pitch or sideways for volume. Use + beside the bars to copy one."
        }
        _ => zh,
    }
}
