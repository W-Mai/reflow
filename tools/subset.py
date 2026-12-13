"""Regenerate the offline Simplified Chinese subset using fonttools."""
import pathlib, sys
from fontTools import subset
from fontTools.ttLib import TTFont
root = pathlib.Path(__file__).resolve().parents[1]
source = pathlib.Path(sys.argv[1])
text = ''.join(p.read_text() for p in (root / 'src').glob('*.rs'))
wanted = {ord(c) for c in text if ord(c) > 127}
font = TTFont(source, recalcTimestamp=False)
font.flavor = None
# Song names come from the keyboard, not just the built-in UI strings.
wanted.update(c for c in font.getBestCmap() if 0x3000 <= c <= 0x9fff or 0xff01 <= c <= 0xffef)
missing = wanted.difference(font.getBestCmap())
print("Missing glyphs", ''.join(chr(i) for i in sorted(missing)))
options = subset.Options()
options.name_IDs = ['*']
options.hinting = False
options.layout_features = []
sub = subset.Subsetter(options=options)
sub.populate(unicodes=wanted)
sub.subset(font)
for n in font['name'].names:
    name = {1:'Reflow SC',3:'ReflowSC:1.0',4:'Reflow SC Medium',6:'ReflowSC-Medium',16:'Reflow SC'}.get(n.nameID)
    if name:n.string=name.encode(n.getEncoding())
font.save(root / 'assets' / 'ReflowSC.ttf')
