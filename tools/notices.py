"""Prepare the attributions used in the Windows and Mac distributions."""
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / 'docs'
PLANTS = ['island_tree_01','island_tree_02','tree_small_02','jacaranda_tree','fir_tree_01',
          'pine_tree_01','grass_medium_01','shrub_01','shrub_03']

def dependency_notices(file=DOCS/'THIRD_PARTY.txt', targets=('x86_64-pc-windows-msvc',), platform='Windows'):
    packages = {}
    for target in targets:
        cmd = ['cargo','metadata','--format-version','1','--locked','--offline','--filter-platform',target]
        for p in json.loads(subprocess.check_output(cmd, cwd=ROOT))['packages']:
            packages[p['id']] = p
    pkgs = list(packages.values())
    pkgs.sort(key=lambda p:(p['name'].lower(), p['version']))
    def folder(p):
        return Path(p['manifest_path']).parent
    def file_text(f):
        return f.read_text('utf-8-sig').strip()
    def get(name):
        archive=Path(__file__).parent/'licenses'/name
        if archive.is_file(): return file_text(archive)
        return next(file_text(folder(p)/name) for p in pkgs if (folder(p)/name).is_file())
    alternate = {'Apache-2.0':'LICENSE-APACHE','BSL-1.0':'LICENSE-BOOST','CC0-1.0':'LICENSE-CC0'}
    bodies = {}
    def ref(body):
        if not body: raise ValueError('Empty license text')
        return bodies.setdefault(body,f'L{len(bodies)+1:03d}')
    sections = ['ASTRA   |   Third-party software notices',
        f'Dependency inventory for the {platform} target (including transitive and build dependencies).',
        'The identical texts referenced by the package entries appear once below.']
    for p in pkgs:
        if p['name']=='astra': continue
        assert p['source'].startswith('registry+')
        where = folder(p)
        sections.extend(['',f"{p['name']} {p['version']}   |   {p['license']}",p['repository'] or 'https://crates.io/crates/'+p['name']])
        if p['authors']: sections.append(', '.join(p['authors']))
        files=[]
        for f in sorted(where.iterdir()):
            if f.name.lower().startswith(('license','copying','copyright','notice','licence')):
                files.extend([f] if f.is_file() else sorted(x for x in f.rglob('*') if x.is_file()))
        if p.get('license_file') and where/p['license_file'] not in files:
            files.append(where/p['license_file'])
        for f in files:
            sections.append(f"  {f.relative_to(where)} [{ref(file_text(f))}]")
        if not files:
            name=next((k for k in alternate if k in p['license']),None)
            if p['license']=='MIT' and (p['name'].startswith('objc') or p['name'] in ('block','block2','dispatch','malloc_buf')):
                sections.append(f'  MIT [{ref(get("LICENSE-MIT-OBJC"))}]')
                continue
            if name is None: raise ValueError((p['name'],p['license']))
            sections.append(f'  {name} [{ref(get(alternate[name]))}]')
    for body, key in bodies.items():
        sections.extend(['','-'*80,f'[{key}]','',body])
    file.write_text('\n'.join(sections)+'\n',encoding='utf8')
    print(file.name,len(pkgs)-1,'packages,',len(bodies),'texts')

def environment():
    from fetch_sources import surfaces, root, regional, outcrops, rally, fire, river, harbor
    lines=['# Environment scans', '', 'The following model and texture data was sourced from Poly Haven under CC0 1.0.',
           'The game uses derived maps, baked views, mip levels and compressed textures.',
           '', 'https://polyhaven.com/license', 'https://creativecommons.org/publicdomain/zero/1.0/']
    for group,ids in [('textures',surfaces+regional+rally+fire+river+harbor),('models',PLANTS+outcrops)]:
        data = json.loads((root/f'{group}.json').read_text(encoding='utf8'))
        lines.extend(['','## '+group.capitalize(),''])
        for name in ids:
            info=data[name]
            lines.append(f"- {info['name']} — {', '.join(info['authors'])} — https://polyhaven.com/a/{name}")
    (DOCS/'ENVIRONMENT.md').write_text('\n'.join(lines)+'\n',encoding='utf8')

if __name__=='__main__':
    if '--art' in sys.argv:
        environment()
    dependency_notices()
