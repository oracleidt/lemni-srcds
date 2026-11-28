import json, os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'dist', 'THIRD_PARTY_LICENSES.txt')
TARGETS = ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu']
MIT_TEMPLATE = '''MIT License

Copyright (c) %s

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.'''
PREFER = ['MIT', 'Apache-2.0', 'BSD-3-Clause', 'BSD-2-Clause', 'ISC', 'Zlib', 'Unlicense', 'CC0-1.0', '0BSD']


def tree(target):
    out = subprocess.run(['cargo', 'tree', '-p', 'lemni', '-e', 'normal', '--prefix', 'none', '--target', target, '-f', '{p}'], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    names = set()
    for line in out.splitlines():
        line = line.replace(' (*)', '').strip()
        if not line or '(' in line.split(' v', 1)[-1]:
            continue
        parts = line.split(' ')
        if len(parts) >= 2:
            names.add((parts[0], parts[1].lstrip('v')))
    return names


def pick(expr):
    if not expr:
        return 'see license files'
    alts = [a.strip(' ()') for a in re.split(r'\s+OR\s+|/', expr)]
    if ' AND ' in expr:
        return expr
    for p in PREFER:
        if p in alts:
            return p
    return alts[0]


def license_files(d):
    files = []
    for f in sorted(os.listdir(d)):
        u = f.upper()
        if u.startswith(('LICENSE', 'LICENCE', 'COPYING', 'COPYRIGHT', 'UNLICENSE', 'NOTICE')) and os.path.isfile(os.path.join(d, f)):
            files.append(f)
    return files


def choose_file(files, lic):
    key = {'MIT': 'MIT', 'Apache-2.0': 'APACHE', 'Zlib': 'ZLIB', 'Unlicense': 'UNLICENSE', 'BSD-3-Clause': 'BSD', 'BSD-2-Clause': 'BSD', 'ISC': 'ISC'}.get(lic)
    if key:
        m = [f for f in files if key in f.upper()]
        if m:
            return m
    generic = [f for f in files if f.upper().split('.')[0] in ('LICENSE', 'LICENCE', 'COPYING', 'COPYRIGHT', 'UNLICENSE')]
    if generic:
        return generic
    return files[:1]


def main():
    meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1'], cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    pkgs = {(p['name'], p['version']): p for p in meta['packages']}
    used = set()
    for t in TARGETS:
        used |= tree(t)
    rows = []
    texts = {}
    missing = []
    for name, ver in sorted(used):
        p = pkgs.get((name, ver))
        if not p or p.get('source') is None:
            continue
        d = os.path.dirname(p['manifest_path'])
        lic = pick(p.get('license'))
        files = choose_file(license_files(d), lic)
        rows.append((name, ver, p.get('license') or 'see license files', lic))
        if not files:
            missing.append((name, ver, lic, ', '.join(p.get('authors') or []) or name + ' authors'))
        for f in files:
            body = open(os.path.join(d, f), encoding='utf-8', errors='replace').read().strip()
            texts.setdefault(body, []).append('%s %s' % (name, ver))
    apache = next((b for b in texts if b.lstrip().startswith('Apache License') and 'Version 2.0' in b[:200]), None)
    for name, ver, lic, authors in missing:
        if lic == 'Apache-2.0' and apache:
            texts.setdefault(apache, []).append('%s %s' % (name, ver))
        else:
            body = MIT_TEMPLATE % authors
            texts.setdefault(body, []).append('%s %s' % (name, ver))
    extra = [
        ('LuaJIT', os.path.join(ROOT, 'vendor', 'luajit-src', 'luajit2', 'COPYRIGHT'), 'MIT'),
        ('mlua', os.path.join(ROOT, 'vendor', 'mlua', 'LICENSE'), 'MIT'),
    ]
    for name, path, lic in extra:
        rows.append((name, 'vendored', lic, lic))
        texts.setdefault(open(path, encoding='utf-8', errors='replace').read().strip(), []).append(name)
    rows.append(('SQLite', 'bundled with rusqlite', 'Public Domain', 'Public Domain'))
    lines = []
    lines.append('Lemni SRCDS includes the following third-party software.')
    lines.append('Where a component is offered under several licenses, it is used under the one listed in brackets.')
    lines.append('')
    for name, ver, full, chosen in rows:
        lines.append('%s %s: %s [%s]' % (name, ver, full, chosen))
    lines.append('')
    lines.append('SQLite is in the public domain (https://sqlite.org/copyright.html).')
    for body, users in texts.items():
        lines.append('')
        lines.append('=' * 78)
        lines.append('Used by: ' + ', '.join(sorted(set(users))))
        lines.append('=' * 78)
        lines.append('')
        lines.append(body)
    text = '\n'.join(lines).replace('-', '-').replace('-', '-') + '\n'
    with open(OUT, 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)
    print('components', len(rows), 'license texts', len(texts), '->', OUT)


if __name__ == '__main__':
    main()
