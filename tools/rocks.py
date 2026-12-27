"""Bake scanned rocks into normalized, triplanar geometry with two LODs and cavity."""
import numpy as np
import trimesh
from geometry import Model,SRC,OUT
from fetch_sources import outcrops
import struct

def reduce(key,n):
    _,_,p,_,f,_=Model(SRC/key/'data.gltf').parts[0]
    p -= (p.min(axis=0)+p.max(axis=0))/2
    p /= np.maximum(np.ptp(p,axis=0),1e-5)
    source=trimesh.Trimesh(p,f)
    # Keep the primary rock and remove small islands from photogrammetry.
    reduced=source.simplify_quadric_decimation(face_count=n,aggression=5)
    parts=reduced.split(only_watertight=False,repair=False)
    reduced=max(parts,key=lambda x: x.area)
    reduced.remove_unreferenced_vertices()
    v=reduced.vertices.copy()
    n=reduced.vertex_normals.copy()
    # Estimate concavity in normalized space over all one-ring edges.
    a,b=reduced.edges.T
    diff=v[b]-v[a]
    local=np.maximum(-.35,np.einsum('ij,ij->i',diff,n[a])/np.maximum(1e-6,np.linalg.norm(diff,axis=1)))
    ao=np.clip(.91-1.31*np.bincount(a,local,minlength=len(v))/np.maximum(1,np.bincount(a,minlength=len(v))),.39,1.)
    ind=reduced.faces.reshape(-1)
    print(key,len(v),len(ind)//3,np.min(v,axis=0).round(2),np.max(v,axis=0).round(2))
    return np.c_[v,n,ao].astype('<f4'),ind.astype('<u4')

def bake():
    with (OUT/'rocks.bin').open('wb') as dst:
        for k,key in enumerate(outcrops):
            for amount in ([5100,510] if k==0 else [1060,150]):
                v,i=reduce(key,amount)
                dst.write(struct.pack('<II',len(v),len(i)))
                dst.write(v.tobytes())
                dst.write(i.tobytes())
if __name__=='__main__':bake()
