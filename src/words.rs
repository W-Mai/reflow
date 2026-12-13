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
        ][inst as usize]
    }
}
pub fn tr(d: &EditorHandle, zh: &'static str) -> &'static str {
    if !d.english() {
        return zh;
    }
    match zh {
        "<  上一个音" => "<  Prev",
        "下一个音  >" => "Next  >",
        "拍" => "beats",
        "打开乐谱" => "Open score",
        "删除音块" => "Delete pad",
        "点音块试听，上下拖调音高" => "Tap to listen. Drag up or down to retune.",
        "亮色" => "Light",
        "暗色" => "Dark",
        "小节" => "Bar",
        "导出" => "Export",
        "拆成旋律" => "Melody",
        "叠成和弦" => "Chord",
        "乐谱  .json" => "Score  .json",
        "整首作品，可在排练里重新打开" => "Entire score. Reopen it in Reflow.",
        "当前小节，嵌入 Mirui 应用" => "Embed this bar in a Mirui app.",
        "当前小节，供 Reflow 宿主动态加载" => "Load this bar in a Reflow VM host.",
        "点曲名试听，点音块开始编辑" => "Pick a track to play. Tap any pad to edit.",
        "保存整首或导出当前小节" => "Save the whole score or export this bar",
        "从零开始，点新建     /     试听示例后，撤销可恢复原作" => {
            "Choose New to start from scratch. Undo restores the score you were working on."
        }
        "乐谱保存全部小节     /     代码和模块保留当前排列" => {
            "JSON keeps every bar. Rust and MirVM capture the current layout."
        }
        "点音名换音     /     拆成旋律让两音先后响，叠成和弦让两音一起响" => {
            "Tap a note name. Melody plays two notes in sequence. Chord plays them together."
        }
        "空格  播放或停止" => "Space  Play / stop",
        "已请求下载，请查看浏览器下载列表" => {
            "Check your browser downloads for the file."
        }
        "导出失败，请尝试更简单的小节" => {
            "Could not export this bar. Try a simpler layout."
        }
        "+  新建" => "+  New",
        "示例" => "Demos",
        "撤销" => "Undo",
        "重做" => "Redo",
        "打开" => "Open",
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
        "已静音" => "Muted",
        "取消静音" => "Unmute",
        "左右拆分" => "Split L / R",
        "上下拆分" => "Split T / B",
        "音高" => "Pitch",
        "音量" => "Volume",
        "音色" => "Instrument",
        "导出 Rust" => "Export Rust",
        "大小" => "Size",
        "间距" => "Gap",
        "行列互换" => "Flip group",
        "每轮换位" => "Orbit",
        "删除" => "Delete",
        "复制小节" => "Copy bar",
        "删小节" => "Drop bar",
        "音名" => "Note",
        "花瓣" => "Petals",
        "轮廓" => "Shape",
        "正上方是 C，顺时针一格升半音" => "C on top, clockwise by semitone",
        "升一个八度，多一瓣" => "One more petal per octave",
        "音量越大，花瓣张得越开" => "Louder notes open wider",
        "音色决定线形，光随余音消退" => "The glow fades with the sound",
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
        "上滑升高，下滑降低     /     亮点走一圈就是一个八度" => {
            "Drag up to raise the pitch, down to lower it. One turn is an octave."
        }
        "向右更响，向左更轻     /     音量降到零时，花瓣收成圆环" => {
            "Drag right for louder, left for softer. At zero, the petals close into a ring."
        }
        "拖到另一个音块上松手，交换它们的声音" => {
            "Drop on another pad to swap sounds."
        }
        "点一首立即播放，撤销可恢复原作" => {
            "Tap a track to play it. Undo brings back your previous score."
        }
        "把一个音块拖到另一个上交换声音     /     每轮换位会让本组音块依次移动" => {
            "Drag pads to swap sounds     /     Orbit shifts the group one step each bar"
        }
        "小音块的亮点表示音名     /     试着上下拖动，看亮点怎么走" => {
            "A bright dot marks the note on small pads     /     Drag up or down to move it"
        }
        "点中心试听，点外圈换音     /     上下拖调音高，左右拖调音量     /     左右拆分先后响，上下拆分一起响" => {
            "Tap to hear a note     /     Tap the ring to retune     /     Split left-right for a melody, top-bottom for a chord"
        }
        "当前纵向扫描     /     上下拆分先后响，左右拆分一起响" => {
            "Vertical scan     /     Split top-bottom for a melody, left-right for a chord"
        }
        HINT => {
            "Tap to listen. Drag vertically for pitch or sideways for volume. Use + beside the bars to copy one."
        }
        _ => zh,
    }
}
