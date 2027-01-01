"""Recreate the vendored desktop faces with fonttools 4.60.2 from Google Fonts."""
import hashlib
from pathlib import Path
import sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

assets = Path(__file__).resolve().parents[1] / "src/assets/fonts"
source = Path(sys.argv[1])
for family, name, digest in (
    ('Inter','inter','29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031'),
    ('NotoSansSC','notosanssc','a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da'),
):
    path = source / (name + '.ttf')
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f'Unexpected font input: {path}')
    for weight in (500, 600):
        font = TTFont(path, recalcTimestamp=False)
        axes = {'wght': weight}
        if family == 'Inter':
            axes['opsz'] = 14
        instantiateVariableFont(font, axes, inplace=True, updateFontNames=True)
        if family == 'Inter':
            # egui draws glyphs directly and does not enable OpenType tnum.
            gsub = font['GSUB'].table
            feature = next(f.Feature for f in gsub.FeatureList.FeatureRecord if f.FeatureTag == 'tnum')
            digits = range(48,58)
            for idx in feature.LookupListIndex:
                for rule in gsub.LookupList.Lookup[idx].SubTable:
                    for table in font['cmap'].tables:
                        if table.isUnicode() and table.format in (4,12):
                            for code in digits:
                                glyph = table.cmap[code]
                                table.cmap[code] = rule.mapping.get(glyph,glyph)
            assert len({font['hmtx'][font.getBestCmap()[c]][0] for c in digits}) == 1
        dest = assets / f'{family}-{weight}.ttf'
        font.save(dest)
        print(dest, flush=True)
