"""Rebuild the offline 24 kHz sample bank. Needs NumPy, curl and FFmpeg."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from struct import pack
import subprocess
import numpy as np

project = Path(__file__).resolve().parents[1]
cache = project/'local'/'raw'
cache.mkdir(parents=True, exist_ok=True)
# Instruments, root pitches, usable seconds, target level for early RMS
groups = [
    ('piano', 'C2 Fs2 C3 E3 G3 C4 E4 A4 C5 E5 G5 A5 C6 E6 G6 C7', 3.15, .19),
    ('guitar-nylon', 'A2 Cs3 Fs3 A3 Cs4 E4 A4 Cs5 Fs5 A5', 1.85, .175),
    ('bass-electric', 'E1 G1 Cs2 E2 As2 Cs3 G3 E4', 1.65, .18),
    ('cello', 'C2 F2 A2 C3 E3 A3 C4 E4 A4 C5', 2.8, .173),
    ('guitar-electric', 'E2 A2 C3 Fs3 A3 C4 Fs4 A4 C5 Fs5 A5 C6', 1.95, .175),
]
rate = 24000
def process(entry):
    index, key = entry
    name, _, duration, target = groups[index]
    src = cache / f'{name}-{key}.mp3'
    if not src.exists():
        url = f'https://raw.githubusercontent.com/nbrosowsky/tonejs-instruments/master/samples/{name}/{key}.mp3'
        subprocess.run(['curl','-fsSL','--retry','2',url,'-o',src], check=True)
    data = subprocess.check_output(['ffmpeg','-v','error','-i',src,'-t','4','-ar',str(rate),
                                    '-ac','1','-f','f32le','-'])
    x = np.frombuffer(data,dtype='<f4').astype(float)
    midi = 12*(int(key[-1])+1)+[0,2,4,5,7,9,11]['CDEFGAB'.index(key[0])]+('s' in key)
    start = max(0, np.argmax(np.abs(x)>.045*np.max(np.abs(x)))-60)
    x = x[start:start+round(rate*duration)]
    x -= x.mean()
    x[:35] *= np.linspace(0,1,35)
    x[-4800:] *= np.linspace(1,0,4800)**2
    rms = np.sqrt(np.mean(x[:rate//3]**2))
    x *= target/rms
    # Softly round off exceptional pick transients.
    x = np.clip(np.tanh(x),-1,1)
    return pack('<BBI',index,midi,len(x)) + np.rint(x*32767).astype('<i2').tobytes()

if __name__ == '__main__':
    entries = [(i,k) for i,(_,keys,_,_) in enumerate(groups) for k in keys.split()]
    with ThreadPoolExecutor(5) as pool:
        (project/'assets'/'voices.pcm').write_bytes(b''.join(pool.map(process,entries)))
