# Cut the named guides' blocks out of a compiled pack: blocks.py <addon dir> <list> <out dir>
import os, re, sys
addon, names, out = sys.argv[1:4]
want = [l.split() for l in open(names) if l.strip()]
packs = {}
for pack, guide in want:
    if pack not in packs:
        parts = re.split(r'(?m)^-- Source: (\S+)\n', open(f'{addon}/{pack}/Guides.lua', encoding='utf-8').read())
        packs[pack] = dict(zip(parts[1::2], parts[2::2]))
    body = packs[pack].get(guide)
    if body is None:
        print('no block', guide); continue
    path = f'{out}/{pack}/{guide}.lua'
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(body)
