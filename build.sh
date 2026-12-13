#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Rust panic messages can otherwise contain the developer's home directory.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home/build"
cargo build --locked --release --features compiler,render --target wasm32-unknown-unknown
wasm-bindgen --target no-modules --out-dir target/pkg target/wasm32-unknown-unknown/release/reflow.wasm
python3 - <<'PY'
from pathlib import Path
from base64 import b64encode
from gzip import compress
from html import escape
from tools.notices import notices
js = Path('target/pkg/reflow.js').read_text()
wasm = b64encode(compress(Path('target/pkg/reflow_bg.wasm').read_bytes(), compresslevel=6, mtime=0)).decode()
page = '''<!doctype html><html lang="zh-CN">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="description" content="排练 Reflow · 把界面当乐谱。Play a layout like an instrument.">
<title>Reflow · 排练</title>
<style>
* {margin:0} body {background:var(--page,#090c16); display:grid; min-height:100dvh; place-items:center}
@media(prefers-color-scheme:light){:root{--page:#f2f5fc}}
canvas {width:min(100vw,181.81dvh,1600px);height:min(100dvh,111.66vw,1786px);display:block;outline:none;touch-action:none;user-select:none}
@media(max-aspect-ratio: 9/10) {
  canvas { width:min(100vw,80dvh,900px);height:min(100dvh,250vw,2250px) }
}
</style>
<div id="loading" role="status" style="position:absolute;color:#8294bc;font:18px system-ui">排练 · Loading Reflow…</div>
<canvas width="1200" height="750" aria-label="排练，点音块试听，按空格播放或停止"></canvas>
__PREVIEW__
<script id="engine">
__GLUE__
</script>
<script>
(async () => {
 const data = '__WASM__';
 let compressed;
 if (Uint8Array.fromBase64) compressed = Uint8Array.fromBase64(data);
 else {
   const binary = atob(data);
   compressed = new Uint8Array(binary.length);
   for (let i=0;i<binary.length;i++) compressed[i] = binary.charCodeAt(i);
 }
 const stream = new Blob([compressed]).stream().pipeThrough(new DecompressionStream('gzip'));
 const module_or_path = await new Response(stream).arrayBuffer();
 await wasm_bindgen({module_or_path});
 const synth = new wasm_bindgen.Reflow(document.querySelector('canvas'));
 const portrait = matchMedia('(max-aspect-ratio: 9/10)');
 const canvas = document.querySelector('canvas');
 const fit = () => {
   const {width,height} = canvas.getBoundingClientRect();
   if (width && height) synth.viewport(portrait.matches, Math.round(1200 * height / width));
 };
 fit();
 new ResizeObserver(fit).observe(canvas);
 portrait.addEventListener('change', fit);
 const themeKey = 'reflow.theme.v1';
 const system = matchMedia('(prefers-color-scheme: light)');
 let preferred = null;
 try { preferred = localStorage.getItem(themeKey); } catch {}
 let light = preferred ? preferred === 'light' : system.matches;
 const backdrop = value => document.documentElement.style.setProperty('--page', value ? '#f2f5fc' : '#090c16');
 synth.theme(light);
 backdrop(light);
 system.addEventListener('change', e => {
   if (!preferred) { light = e.matches; synth.theme(light); backdrop(light); }
 });
 const notationKey = 'reflow.notation.v1';
 try { synth.restore_notation(localStorage.getItem(notationKey) || ''); } catch {}
 const localeKey = 'reflow.language.v1';
 const applyLanguage = en => {
   document.documentElement.lang = en ? 'en' : 'zh-CN';
   document.querySelector('canvas').setAttribute('aria-label', en ? 'Reflow. Tap a pad to audition it. Press Space to start or stop.' : '排练，点音块试听，按空格播放或停止');
 };
 try { synth.language(localStorage.getItem(localeKey)==='en'); } catch {}
 let english = synth.english();
 applyLanguage(english);
__FILES__
 const cache = 'reflow.local.v1.' + location.pathname;
 let restored = null;
 try { restored = localStorage.getItem(cache); } catch {}
 if (restored) synth.load(restored); else synth.welcome();
 updateTitle();
 let last = synth.revision();
 const modifiers = e => synth.additive(e.shiftKey || e.metaKey || e.ctrlKey);
 window.addEventListener('copy', e => {
   if (rename.open || preview.open || !e.clipboardData) return;
   const pads = synth.copy_pads();
   if (pads) {
     e.clipboardData.setData('text/plain', pads);
     e.preventDefault();
   }
 });
 window.addEventListener('paste', e => {
   if (!rename.open && !preview.open && e.clipboardData && synth.paste_phrase(e.clipboardData.getData('text/plain'))) e.preventDefault();
 });
 window.addEventListener('keyup', modifiers);
 window.addEventListener('blur', () => synth.additive(false));
 canvas.addEventListener('pointerdown', modifiers, true);
 window.addEventListener('keydown', e => {
   if (rename.open || preview.open || e.isComposing) return;
   modifiers(e);
   const command = e.metaKey || e.ctrlKey;
   const key = e.key.toLowerCase();
   const action = command && key === 'z' ? (e.shiftKey ? 'redo' : 'undo')
       : command && key === 'a' ? 'all'
       : !command && !e.altKey && e.shiftKey && key === 'v' ? 'same'
       : command && key === 's' ? 'save'
       : command && key === 'o' ? 'open'
       : !command && !e.altKey && key === 't' ? 'theme'
       : key === 'f2' ? 'rename'
       : key === 'enter' && synth.reading() ? 'enter'
       : key === 'escape' ? 'escape'
       : !command && !e.altKey && key === '[' ? 'prev'
       : !command && !e.altKey && key === ']' ? 'next'
       : !command && !e.altKey && e.shiftKey && key === 'arrowup' ? 'semitone-up'
       : !command && !e.altKey && e.shiftKey && key === 'arrowdown' ? 'semitone-down'
       : !command && !e.altKey && ['q','l','b','n','v','z','x','-','i','0','1','2','3','4','5','6','7','8','h',' ', 'arrowleft','arrowright','arrowup','arrowdown','m','f'].includes(key) ? key : null;
   if (action) { e.preventDefault(); if (!e.repeat || action.startsWith("arrow")) synth.key(action); }
 });
 const draw = () => {
   synth.tick();
   const notation = synth.take_notation_change();
   if (notation) {
     try { localStorage.setItem(notationKey, notation); } catch {}
   }
   if (synth.english()!==english) {
     english = !english;
     applyLanguage(english);
     updateTitle();
     try { localStorage.setItem(localeKey,english?'en':'zh'); } catch {}
   }
   if (synth.light() !== light) {
     light = synth.light();
     backdrop(light);
     preferred = light ? 'light' : 'dark';
     try { localStorage.setItem(themeKey,preferred); } catch {}
   }
   const request = synth.take_request();
   if (request === 7) editTitle();
   if (request === 1) { picker.value = ''; picker.click(); }
   if (request >= 2 && request <= 6) save(request);
   const rev = synth.revision();
   if (last !== rev) {
     last = rev;
     updateTitle();
     try { localStorage.setItem(cache, synth.score()); } catch {}
   }
   requestAnimationFrame(draw);
 };
 draw();
 document.querySelector('#loading').remove();
})().catch(err=>{
 document.querySelector('#loading').textContent='请使用新版浏览器打开 · Open in a recent browser';
 console.error(err);
});
</script>
<pre id="credits" hidden>__CREDITS__</pre>
</html>
'''
credits = notices()
Path('target/credits.txt').write_text(credits, encoding='utf-8')
page = page.replace('__PREVIEW__', Path('tools/preview.html').read_text()+Path('tools/rename.html').read_text()).replace('__FILES__', Path('tools/files.js').read_text())
page = page.replace('__GLUE__', js).replace('__WASM__', wasm).replace('__CREDITS__', escape(credits))
Path('target/reflow.html').write_text(page, encoding='utf-8')
PY
