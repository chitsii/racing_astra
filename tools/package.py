"""Build the portable x64 edition, stage only runtime files, and verify the archive."""
from __future__ import annotations
import argparse
import re
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT=Path(__file__).resolve().parents[1]
TARGET='x86_64-pc-windows-msvc'
EXE=ROOT/'target'/TARGET/'release'/'astra.exe'
DIST=ROOT/'dist'
ZIP=DIST/'ASTRA-Windows-x64.zip'

def build(jobs):
    env=dict(os.environ)
    # Diagnostic locations are embedded even in a stripped Rust executable.
    # Remap them before building a distributable Windows binary.
    flags=['-C', 'target-feature=+crt-static']
    for path,label in [(Path.home(),'user'),(Path(os.environ.get('CARGO_HOME',Path.home()/'.cargo')),'cargo'),
                       (ROOT,'astra')]:
        for prefix in dict.fromkeys((str(path.resolve()),path.resolve().as_posix())):
            flags.append(f'--remap-path-prefix={prefix}={label}')
    env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(flags)
    subprocess.run(['cargo','build','--locked','--release','--target',TARGET,'-j',str(jobs)],cwd=ROOT,env=env,check=True)

def check_runtime(path):
    import pefile
    with pefile.PE(str(path), fast_load=True) as pe:
        pe.parse_data_directories(directories=[1])
        deps=sorted({i.dll.decode().lower() for i in pe.DIRECTORY_ENTRY_IMPORT})
        print('PE imports',', '.join(deps),flush=True)
        assert pe.FILE_HEADER.Machine==0x8664 and pe.OPTIONAL_HEADER.Subsystem==2
        assert not [s for s in deps if s.startswith(('vcruntime','msvcp','ucrtbase','api-ms-win-crt-'))]

def runtime_files():
    for folder,allowed in {'assets':{'.bin','.png','.ico','.ttf','.car','.lod','.ogg','.txt'}, 'shaders':{'.wgsl'}}.items():
        for file in sorted((ROOT/folder).iterdir()):
            if file.name=='DXC-NOTICES.txt':  # Older local installations used a separate NuGet distribution.
                continue
            if file.suffix.lower() in allowed and file.is_file():
                yield file, file.relative_to(ROOT)
    for name in ('LICENSE','CREDITS.md','docs/ENVIRONMENT.md','docs/ASSETS.md','docs/DXC-LICENSES.txt'):
        yield ROOT/name,Path(name)

def inputs():
    yield EXE, Path('ASTRA.exe')
    yield from runtime_files()
    for name in ('遊び方.txt','docs/THIRD_PARTY.txt'):
        yield ROOT/name,Path(name)

def verify(archive:Path):
    with zipfile.ZipFile(archive) as z:
        paths={'ASTRA/'+r.as_posix():f for f,r in inputs()}
        assert set(z.namelist())==set(paths)
        for name,source in paths.items():
            assert z.read(name)==source.read_bytes(), name

def package():
    check_runtime(EXE)
    DIST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=DIST) as tmp:
        root=Path(tmp)
        fresh=root/ZIP.name
        with zipfile.ZipFile(fresh,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=6) as z:
            for source,rel in inputs():
                z.write(source,'ASTRA/'+rel.as_posix())
        verify(fresh)
        with zipfile.ZipFile(fresh) as z:
            z.extractall(root)
        for _,rel in inputs():
            dest=DIST/'ASTRA'/rel
            dest.parent.mkdir(parents=True,exist_ok=True)
            source=root/'ASTRA'/rel
            if not dest.exists() or source.read_bytes()!=dest.read_bytes():
                os.replace(source,dest)
        os.replace(fresh,ZIP)
    digest=sha256(ZIP.read_bytes()).hexdigest()
    ZIP.with_suffix('.zip.sha256').write_text(f'{digest}  {ZIP.name}\n', encoding='ascii')
    print('Verified', ZIP.name, ZIP.stat().st_size,'bytes', digest, flush=True)

def smoke():
    """Run the actual unpacked binary with an unrelated working directory."""
    verify(ZIP)
    (ROOT/'shots').mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT/'shots', prefix='展開 テスト ') as tmp:
        with zipfile.ZipFile(ZIP) as z: z.extractall(tmp)
        r=subprocess.run([Path(tmp)/'ASTRA'/'ASTRA.exe','--smoke'],cwd=ROOT/'tools',
                         env=dict(os.environ,LOCALAPPDATA=str(Path(tmp)/'profile')),capture_output=True,timeout=135)
        log=r.stdout+r.stderr
        (ROOT/'shots'/'portable.log').write_bytes(log)
        print(log.decode('utf-8','replace')[-1600:])
        r.check_returncode()
        assert b'SMOKE OK' in log

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--jobs',type=int,default=4)
    parser.add_argument('--reuse',action='store_true')
    parser.add_argument('--smoke',action='store_true')
    parser.add_argument('--build-only',action='store_true')
    parser.add_argument('--edition', help="stage a separate playable build under dist")
    opt=parser.parse_args()
    if opt.edition:
        if not re.fullmatch('[a-zA-Z0-9_-]+',opt.edition):
            parser.error('Use a simple edition name')
        DIST=DIST/opt.edition
        DIST.mkdir(exist_ok=True,parents=True)
        ZIP=DIST/'ASTRA-Windows-x64.zip'
    if not opt.reuse: build(opt.jobs)
    if not opt.build_only: package()
    if opt.smoke: smoke()
