 const preview = document.querySelector('#preview');
 const player = preview.querySelector('audio');
 const wav = preview.querySelector('a');
 const close = preview.querySelector('button');
 close.onclick = () => preview.close();
 preview.onclose = () => {
   player.pause();
   player.removeAttribute('src');
   player.load();
   URL.revokeObjectURL(wav.href);
   wav.removeAttribute('href');
 };
 preview.addEventListener('keydown', e => {
   if (e.key !== ' ' || e.target === player) return;
   e.preventDefault();
   if (e.repeat) return;
   if (player.paused) player.play().catch(() => {});
   else player.pause();
 });
 function listen(name, {bytes,bpm,beats,bars,notes}) {
   synth.begin_preview();
   document.querySelector('#clip').textContent = name;
   const count = notes + (english ? (notes === 1 ? ' note' : ' notes') : ' 个音符');
   const span = bars > 1 ? bars + (english ? ' bars · ' : ' 小节 · ') : '';
   preview.querySelector('small').textContent = bpm+' BPM · '+beats+'/4 · '+span+count;
   close.setAttribute('aria-label', english ? 'Close' : '关闭');
   preview.classList.toggle('light',light);
   // Display the peak of each block of signed stereo PCM after the WAV header.
   const samples = new DataView(bytes.buffer, bytes.byteOffset+44, bytes.length-44);
   let path = '';
   for (let i=0; i<96; ++i) {
     let peak = 0;
     const edge = Math.floor(samples.byteLength/2*(i+1)/96);
     for (let j=Math.floor(samples.byteLength/2*i/96); j<edge; j++) {
       peak = Math.max(peak, Math.abs(samples.getInt16(j*2,true)));
     }
     const h = 1+Math.round(37*Math.sqrt(peak/32768));
     path += 'M'+(2+4*i)+' '+(40-h)+'v'+(2*h);
   }
   preview.querySelector('path').setAttribute('d',path);
   wav.download = name.slice(0,-5)+'.wav';
   player.src = wav.href = URL.createObjectURL(new Blob([bytes],{type:'audio/wav'}));
   preview.showModal();
 }
 // Run MirVM in an isolated instance and commit only a validated score.
 const renderer = new Blob([document.querySelector('#engine').textContent,
   document.querySelector('#renderer').textContent], {type:'text/javascript'});
 let busy = false;
 async function runWorker({bytes, edit = false, score}) {
   busy = true;
   if (score !== undefined) synth.exporting_song();
   else if (!edit) synth.rendering();
   const url = URL.createObjectURL(renderer);
   let worker, timer;
   try {
     worker = new Worker(url);
     return await new Promise((resolve,reject) => {
       timer = setTimeout(reject, edit ? 12000 : 30000);
       worker.onerror = reject;
       worker.onmessage = ({data}) => data ? resolve(data) : reject();
       worker.postMessage({binary:module_or_path,bytes,edit,score},bytes ? [bytes.buffer] : []);
     });
   } finally {
     clearTimeout(timer);
     worker?.terminate();
     URL.revokeObjectURL(url);
     busy = false;
   }
 }
 const picker = document.createElement('input');
 picker.type = 'file';
 picker.accept = '.json,application/json,.mirx';
 async function openFile(file, previewOnly = false) {
   if (!file || busy || preview.open) return;
   const name = file.name.toLowerCase();
   if (name.endsWith('.rs')) return synth.downloaded(3);
   const module = name.endsWith('.mirx');
   if (file.size > (module ? synth.mirx_limit() : 524288)) return synth.file_error();
   try {
     if (module) {
       const result = await runWorker({bytes:new Uint8Array(await file.arrayBuffer()), edit:!previewOnly});
       if (result.score) synth.load_bar(JSON.stringify(result.score),result.legacy);
       else listen(file.name,result);
     }
     else if (name.endsWith('.json') || file.type === 'application/json') synth.load(await file.text());
     else synth.file_error();
   } catch {
     if (module) synth.preview_error();
     else synth.file_error();
   }
 }
 picker.onchange = () => openFile(picker.files[0]);
 window.addEventListener('dragover', e => e.preventDefault());
 window.addEventListener('drop', e => { e.preventDefault(); openFile(e.dataTransfer.files[0],e.altKey); });
 async function save(request) {
   const a = document.createElement('a');
   let payload;
   try {
     if (request === 5 || request === 6) {
       if (busy) return;
       const job = request === 6 ? {score:synth.score()} : {bytes:synth.bundle()};
       payload = (await runWorker(job)).bytes;
     } else if (request === 4) payload = synth.bundle();
     else if (request === 3) payload = synth.rust();
     else payload = synth.score();
   } catch {
     if (request === 5) synth.preview_error();
     if (request === 6) synth.song_error();
     return;
   }
   const [name,type] = {
     2:['Reflow.score.json','application/json'],
     3:['bar.rs','text/plain'],
     4:['bar.mirx','application/octet-stream'],
     5:['bar.wav','audio/wav'],
     6:['song.mirx','application/octet-stream']
   }[request];
   a.download = name;
   a.href = URL.createObjectURL(new Blob([payload], {type}));
   a.click();
   synth.downloaded(request);
   setTimeout(() => URL.revokeObjectURL(a.href), 15000);
 }
