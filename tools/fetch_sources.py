"""Download CC0 environment scans, CC-BY car geometry and OFL fonts for baking."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, urllib.request, time

root = Path(__file__).resolve().parents[1] / 'source_art'
root.mkdir(exist_ok=True)

def get(url, path, checksum=None):
    path = root/path
    if not path.is_file() or (checksum and hashlib.md5(path.read_bytes()).hexdigest()!=checksum):
        path.parent.mkdir(exist_ok=True, parents=True)
        for i in range(3):
            try:
                with urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'Astra-Game-Art-Bake/1.0'}),timeout=45) as r:
                    data=r.read()
                if checksum and hashlib.md5(data).hexdigest()!=checksum:
                    raise ValueError('Content checksum failed')
                path.write_bytes(data)
                break
            except Exception as e:
                if i==2: raise
                time.sleep(1+i)
    return path

surfaces=['asphalt_track','aerial_asphalt_01','brushed_concrete_03','marble_cliff_06','grass_ground','aerial_grass_rock','rocky_terrain_02','bicolour_gravel','coast_land_rocks_01','leafy_grass','asphalt_04','bark_brown_01','coast_sand_03','rock_wall_02']
plants=['island_tree_01','island_tree_02','pine_tree_01','fir_tree_01','shrub_03','shrub_01','grass_medium_01','coastal_cliff_02','coast_rocks_02','jacaranda_tree','tree_small_02']

regional=['dry_ground_rocks','cracked_red_ground','sandstone_cracks','old_sandstone_02',
          'snow_02','snow_field_aerial','asphalt_snow','cliff_side']
rally=['muddy_tracks','red_dirt_mud_01','gravel_road','red_mud_stones','dry_river_pebbles']
fire=['dark_rock','dark_rock_02','rocky_gravel','rock_boulder_cracked']
river=['mossy_rock','rock_pitted_mossy','mossy_sandstone','concrete_moss']
harbor=['rusty_painted_metal','rusty_metal_03','box_profile_metal_sheet','metal_plate_02','painted_concrete_02','metal_grate_rusty']
outcrops=['namaqualand_cliff_01','namaqualand_boulder_02','namaqualand_boulder_03']
def poly(key):
    try:
        j=json.loads(get('https://api.polyhaven.com/files/'+key,key+'.json').read_text('utf8'))
        if key in surfaces+regional+rally+fire+river+harbor:
            res='2k'
            for mode in ['Diffuse','nor_gl','arm']:
                if mode in j:
                    obj=j[mode][res]['jpg']
                    get(obj['url'],key+'/'+mode+'.jpg',obj['md5'])
        else:
            gltf=j['gltf']['1k']['gltf']
            get(gltf['url'],key+'/data.gltf',gltf['md5'])
            for k, data in j.items():
                if 'alpha' in k.lower() and '1k' in data:
                    info=data['1k']['png']
                    get(info['url'],key+'/alpha.png',info['md5'])
            for file,obj in gltf['include'].items():
                if not any(tag in file.lower() for tag in ['_nor_', '_arm_','_rough_','_disp_', '_ao_']):
                    if '..' in file or file.startswith('/'): raise ValueError(file)
                    get(obj['url'],key+'/'+file,obj['md5'])
        print('OK',key,flush=True)
    except Exception as e:
        print('FAILED',key,repr(e),flush=True)
if __name__=='__main__':
    with ThreadPoolExecutor(6) as pool: list(pool.map(poly,surfaces+plants+regional+outcrops+rally+fire+river+harbor))
    for group in ['models','textures']:
        get('https://api.polyhaven.com/assets?t='+group,group+'.json')
    get('https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/main/Models/CarConcept/glTF-Binary/CarConcept.glb','concept.glb')
    for folder,name in [('barlowcondensed','BarlowCondensed-SemiBoldItalic.ttf'),('barlowcondensed','BarlowCondensed-BoldItalic.ttf'),('barlow','Barlow-Bold.ttf'),('barlow','Barlow-Medium.ttf'),('notosansjp','NotoSansJP%5Bwght%5D.ttf')]:
        url='https://raw.githubusercontent.com/google/fonts/main/ofl/'+folder+'/'
        get(url+name,name.split('%')[0] if '%' not in name else 'NotoSansJP.ttf')
        get(url+'OFL.txt',folder+'-OFL.txt')
