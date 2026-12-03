import os, re, shutil, subprocess, sys, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, 'release')
TARGET_DIR = os.environ.get('CARGO_TARGET_DIR', os.path.join(ROOT, 'target'))
LINUX_TARGET = 'x86_64-unknown-linux-gnu.2.17'


def version():
    text = open(os.path.join(ROOT, 'Cargo.toml'), encoding='utf-8').read()
    return re.search(r'^\[workspace\.package\][^\[]*?^version\s*=\s*"([^"]+)"', text, re.M | re.S).group(1)


def run(cmd, env=None):
    print('>', ' '.join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True, env=env)


def build(skip):
    env = dict(os.environ)
    for k in [k for k in env if k.upper() == 'NODEFAULTCURRENTDIRECTORYINEXEPATH']:
        env.pop(k, None)
    profile = env.get('LEMNI_PGO_PROFILE')
    if profile and os.path.exists(profile):
        flags = '-Cprofile-use=%s -Cllvm-args=-no-pgo-warn-mismatch' % profile.replace('\\', '/')
        env['RUSTFLAGS'] = (env.get('RUSTFLAGS', '') + ' ' + flags).strip()
        print('using PGO profile', profile, flush=True)
    if 'windows' not in skip:
        run(['cargo', 'build', '--profile', 'dist', '-p', 'lemni'], env)
    if 'linux' not in skip:
        env = dict(env)
        extra = []
        try:
            import ziglang
            extra.append(os.path.dirname(ziglang.__file__))
        except ImportError:
            pass
        msys = os.environ.get('MSYS_BIN', 'C:/msys64/usr/bin')
        env['PATH'] = os.pathsep.join(extra + [env.get('PATH', '')] + ([msys] if os.path.isdir(msys) else []))
        env['LUAJIT_XCFLAGS'] = env.get('LUAJIT_XCFLAGS', '-DLUAJIT_UNWIND_EXTERNAL')
        run(['cargo', 'zigbuild', '--profile', 'dist', '-p', 'lemni', '--target', LINUX_TARGET], env)


def add(z, path, name, executable=False):
    info = zipfile.ZipInfo(name)
    info.compress_type = zipfile.ZIP_DEFLATED
    info.create_system = 3
    info.external_attr = ((0o755 if executable else 0o644) | 0o100000) << 16
    with open(path, 'rb') as f:
        z.writestr(info, f.read(), compresslevel=9)


def add_docs(z):
    tp = os.path.join(ROOT, 'dist', 'THIRD_PARTY_LICENSES.txt')
    subprocess.run([sys.executable, os.path.join(ROOT, 'dist', 'third_party.py'), tp], cwd=ROOT, check=True)
    add(z, os.path.join(ROOT, 'LICENSE.md'), 'LEMNI_LICENSE.txt')
    add(z, tp, 'LEMNI_THIRD_PARTY_LICENSES.txt')


def main():
    skip = set(a.split('=', 1)[1] for a in sys.argv[2:] if a.startswith('--skip='))
    if '--no-build' not in sys.argv:
        build(skip)
    os.makedirs(OUT, exist_ok=True)
    v = version()
    win_exe = os.path.join(TARGET_DIR, 'dist', 'lemni.exe')
    lin_bin = os.path.join(TARGET_DIR, 'x86_64-unknown-linux-gnu', 'dist', 'lemni')
    if os.path.exists(win_exe) and 'windows' not in skip:
        with zipfile.ZipFile(os.path.join(OUT, 'windows.zip'), 'w') as z:
            add(z, win_exe, 'srcds_win64.exe')
            add(z, win_exe, 'srcds.exe')
            add_docs(z)
        print('windows.zip', os.path.getsize(os.path.join(OUT, 'windows.zip')) >> 20, 'MB')
    if os.path.exists(lin_bin) and 'linux' not in skip:
        with zipfile.ZipFile(os.path.join(OUT, 'linux.zip'), 'w') as z:
            add(z, lin_bin, 'lemni_srcds', True)
            for s in ('srcds_run', 'srcds_run_x64'):
                add(z, os.path.join(ROOT, 'dist', 'linux', s), s, True)
            add_docs(z)
        print('linux.zip', os.path.getsize(os.path.join(OUT, 'linux.zip')) >> 20, 'MB')
    sign(v)
    with open(os.path.join(OUT, 'version.txt'), 'w', newline='\n') as f:
        f.write(v)
    print('version.txt', v)


def sign(v):
    key = os.environ.get('LEMNI_SIGNING_KEY')
    zips = [z for z in ('windows.zip', 'linux.zip') if os.path.exists(os.path.join(OUT, z))]
    if not key:
        print('WARNING: LEMNI_SIGNING_KEY is not set, the release is NOT signed and servers will refuse it', flush=True)
        return
    env = dict(os.environ)
    env.pop('RUSTFLAGS', None)
    for k in [k for k in env if k.upper() == 'NODEFAULTCURRENTDIRECTORYINEXEPATH']:
        env.pop(k, None)
    run(['cargo', 'build', '--profile', 'dist', '-p', 'lemni-sign'], env)
    tool = os.path.join(TARGET_DIR, 'dist', 'lemni-sign.exe' if os.name == 'nt' else 'lemni-sign')
    for z in zips:
        path = os.path.join(OUT, z)
        subprocess.run([tool, 'sign', key, v, z, path, path + '.sig'], check=True)
        print(z + '.sig', 'signed', flush=True)


if __name__ == '__main__':
    main()
