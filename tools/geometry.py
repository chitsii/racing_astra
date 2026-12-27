"""Small glTF reader for the fixed set of source models used by the game."""
import json, struct, io
from pathlib import Path
import numpy as np
from PIL import Image
from scipy.spatial.transform import Rotation

ROOT=Path(__file__).resolve().parents[1]
SRC,OUT=ROOT/'source_art',ROOT/'assets'
class Model:
    def __init__(self,path):
        self.path = path
        if path.suffix=='.glb':
            with path.open('rb') as f:
                magic,version,size,n,_=struct.unpack('<4sIIII',f.read(20))
                assert magic==b'glTF' and version==2
                self.g=g=json.loads(f.read(n))
                size,_=struct.unpack('<II',f.read(8))
                self.buffers=[f.read(size)]
        else:
            self.g=g=json.loads(path.read_text('utf8'))
            self.buffers=[(path.parent/e['uri']).read_bytes() for e in g['buffers']]
        self.mats=g['materials']
        self.images={}
        self.parts=[]
        for node in g['scenes'][g.get('scene',0)]['nodes']: self.visit(node,np.eye(4))
    def view(self,i):
        b=self.g['bufferViews'][i]
        o=b.get('byteOffset',0)
        return memoryview(self.buffers[b['buffer']])[o:o+b['byteLength']]
    def data(self,i):
        a=self.g['accessors'][i]
        v=self.g['bufferViews'][a['bufferView']]
        width={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
        dtype=np.dtype({5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4',5122:'<i2'}[a['componentType']])
        stride=v.get('byteStride',dtype.itemsize*width)
        a1=np.ndarray((a['count'],width),dtype,buffer=self.view(a['bufferView']),strides=(stride,dtype.itemsize),offset=a.get('byteOffset',0))
        return a1.astype(float)/np.iinfo(dtype).max if a.get('normalized') else a1
    def image(self,i):
        if i not in self.images:
            img=self.g['images'][self.g['textures'][i]['source']]
            f=(self.path.parent/img['uri']) if 'uri' in img else io.BytesIO(self.view(img['bufferView']))
            self.images[i]=Image.open(f).convert('RGBA')
        return self.images[i]
    def visit(self,i,transform):
        node=self.g['nodes'][i]
        tm=np.eye(4)
        if 'matrix' in node: tm=np.array(node['matrix']).reshape((4,4)).T
        else:
            tm[:3,:3]=Rotation.from_quat(node.get('rotation',[0,0,0,1])).as_matrix()*np.array(node.get('scale',[1,1,1]))
            tm[:3,3]=node.get('translation',[0,0,0])
        tm=transform@tm
        if 'mesh' in node:
            m=self.g['meshes'][node['mesh']]
            name=node.get('name',m.get('name','Part'))
            for prim in m['primitives']:
                attrs={k:self.data(v) for k,v in prim['attributes'].items()}
                p=attrs['POSITION']@tm[:3,:3].T+tm[:3,3]
                n=attrs['NORMAL']@np.linalg.inv(tm[:3,:3])
                n/=np.maximum(np.linalg.norm(n,axis=1,keepdims=True),1e-8)
                inds=self.data(prim['indices']).reshape(-1,3).astype(np.uint32)
                if np.linalg.det(tm[:3,:3])<0:inds=inds[:,::-1].copy()
                self.parts.append((name,prim.get('material',0),p,n,inds,attrs))
        for c in node.get('children',[]): self.visit(c,tm)
if __name__=='__main__':
    import sys
    for model in sys.argv[1:] or ['concept.glb']:
        a=Model(SRC/model)
        print(model,len(a.parts))
        for name,mat,p,n,idx,attrs in a.parts:
            print(f'{name:26s} {mat:2d} {len(idx):6d}',p.min(axis=0).round(3),p.max(axis=0).round(3),*(k for k in attrs if 'TEX' in k))
        for i,mat in enumerate(a.mats):
            print(i,mat.get('name'),mat.get('pbrMetallicRoughness',{}).get('baseColorTexture'),mat.get('occlusionTexture'))
