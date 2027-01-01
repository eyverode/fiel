# python licenses.py: writes NOTICE.txt with the licence of every crate that ends up in the Windows program, plus the fonts.
import json, subprocess, pathlib, re
m = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--filter-platform', 'x86_64-pc-windows-msvc', '--locked'], capture_output=True, check=True).stdout)
by = {p['id']: p for p in m['packages']}; deps = {n['id']: [d['pkg'] for d in n['deps'] if any(k['kind'] is None for k in d['dep_kinds'])] for n in m['resolve']['nodes']}
todo, seen = [m['resolve']['root']], set()
while todo:
    i = todo.pop()
    if i not in seen: seen.add(i); todo += deps[i]
texts, without = {}, []
for p in sorted((by[i] for i in seen if by[i]['source']), key=lambda p: p['name']):
    d = pathlib.Path(p['manifest_path']).parent; name = f"{p['name']} {p['version']} ({p['license'] or 'see text'})"
    files = sorted(f for f in d.iterdir() if f.is_file() and re.match(r'(licen[sc]e|copying|notice|unlicense)', f.name, re.I))
    if not files: without.append(name + ' ' + (p['repository'] or ''))
    for f in files: texts.setdefault('\n'.join(l.rstrip() for l in f.read_text('utf8', 'replace').strip().splitlines()), []).append(name)
for f in sorted(pathlib.Path('comun/fuentes').glob('*.txt')): texts[f.read_text('utf8').strip().replace('\r', '')] = [f.stem.replace('-', ' font, ')]
texts['"Cipher" by Kevin MacLeod (https://incompetech.com)\nLicensed under Creative Commons: By Attribution 4.0\nhttps://creativecommons.org/licenses/by/4.0/\nChanges: shortened and mixed with voice and sound effects.'] = ['"Cipher" (music of the film), CC BY 4.0']
out = 'Fiel includes third-party material. These are its notices and licences.\n\n' + ''.join('=' * 78 + '\n' + '\n'.join(dict.fromkeys(n)) + '\n' + '=' * 78 + '\n' + t + '\n\n' for t, n in texts.items())
if without: out += '=' * 78 + '\nPublished without a licence file of their own; the licence is the one their package declares:\n' + '\n'.join(without) + '\n'
open('NOTICE.txt', 'w', encoding='utf8', newline='\n').write(out)
print(len(seen), 'packages,', len(texts), 'texts,', len(without), 'without a file')
