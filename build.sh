#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Rust panic messages can otherwise contain the developer's home directory.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home/build"
cargo build --locked --release --target wasm32-unknown-unknown
wasm-bindgen --target no-modules --out-dir target/pkg target/wasm32-unknown-unknown/release/reflow.wasm
python3 - <<'PY'
from pathlib import Path
from base64 import b64encode
from html import escape
from tools.notices import notices
js = Path('target/pkg/reflow.js').read_text()
wasm = b64encode(Path('target/pkg/reflow_bg.wasm').read_bytes()).decode()
page = '''<!doctype html><html lang="zh-CN">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="description" content="排练 Reflow · 把界面当乐谱。Play a layout like an instrument.">
<title>Reflow · 排练</title>
<style>
* {margin:0} body {background:#080b13; display:grid; min-height:100dvh; place-items:center}
canvas {width:min(100vw,160dvh,1440px);aspect-ratio:8/5;display:block;outline:none;touch-action:none;user-select:none}
</style>
<canvas width="1200" height="750" aria-label="排练，点音块试听，按空格播放或停止"></canvas>
<script>
__GLUE__
(async () => {
 const module_or_path = Uint8Array.from(atob('__WASM__'), c => c.charCodeAt(0));
 await wasm_bindgen({module_or_path});
 const synth = new wasm_bindgen.Reflow(document.querySelector('canvas'));
 const localeKey = 'reflow.language.v1';
 const applyLanguage = en => {
   document.documentElement.lang = en ? 'en' : 'zh-CN';
   document.title = en ? 'Reflow · Music Studio' : 'Reflow · 排练';
   document.querySelector('canvas').setAttribute('aria-label', en ? 'Reflow. Tap a pad to audition it. Press Space to start or stop.' : '排练，点音块试听，按空格播放或停止');
 };
 try { synth.language(localStorage.getItem(localeKey)==='en'); } catch {}
 let english = synth.english();
 applyLanguage(english);
 const picker = document.createElement('input');
 picker.type = 'file';
 picker.accept = '.json,application/json';
 picker.addEventListener('change', async () => {
   const f = picker.files[0];
   if (!f) return;
   if (f.size > 524288) return synth.file_error();
   try { synth.load(await f.text()); } catch { synth.file_error(); }
 });
 const save = rust => {
   const a = document.createElement('a');
   a.download = rust ? 'bar.rs' : 'Reflow.score.json';
   a.href = URL.createObjectURL(new Blob([rust ? synth.rust() : synth.score()], {type: rust ? 'text/plain' : 'application/json'}));
   a.click();
   setTimeout(() => URL.revokeObjectURL(a.href), 15000);
 };
 const cache = 'reflow.local.v1.' + location.pathname;
 try { const score = localStorage.getItem(cache); if (score) synth.load(score); } catch {}
 let last = synth.revision();
 window.addEventListener('keydown', e => {
   const command = e.metaKey || e.ctrlKey;
   const key = e.key.toLowerCase();
   const action = command && key === 'z' ? (e.shiftKey ? 'redo' : 'undo')
       : command && key === 's' ? 'save'
       : !command && !e.altKey && [' ', 'arrowleft','arrowright','arrowup','arrowdown','m'].includes(key) ? key : null;
   if (action) { e.preventDefault(); if (!e.repeat || action.startsWith("arrow")) synth.key(action); }
 });
 const draw = () => {
   synth.tick();
   if (synth.english()!==english) {
     english = !english;
     applyLanguage(english);
     try { localStorage.setItem(localeKey,english?'en':'zh'); } catch {}
   }
   const request = synth.take_request();
   if (request === 1) { picker.value = ''; picker.click(); }
   if (request === 2 || request === 3) save(request === 3);
   const rev = synth.revision();
   if (last !== rev) {
     last = rev;
     try { localStorage.setItem(cache, synth.score()); } catch {}
   }
   requestAnimationFrame(draw);
 };
 draw();
})();
</script>
<pre id="credits" hidden>__CREDITS__</pre>
</html>
'''
credits = notices()
Path('target/credits.txt').write_text(credits, encoding='utf-8')
page = page.replace('__GLUE__', js).replace('__WASM__', wasm).replace('__CREDITS__', escape(credits))
Path('target/reflow.html').write_text(page, encoding='utf-8')
PY
