"""Print dimensions in metres, including false intersections with the floor."""
from vehicles import vertex,OUT
import numpy as np,struct,zlib,sys

def parts(key):
    data=zlib.decompress((OUT/(key+'.car')).read_bytes())
    offset=0
    for i in range(11):
        *pivot,n,k=struct.unpack_from('<3f2I',data,offset)
        offset+=20
        vs=np.frombuffer(data,dtype=vertex,count=n,offset=offset)
        offset+=vertex.itemsize*n
        idx=np.frombuffer(data,dtype='<u4',count=k,offset=offset)
        offset+=4*k
        if n==0: continue
        assert np.isfinite(vs['p']).all() and np.isfinite(vs['n']).all()
        assert idx.max()<n
        yield i,np.array(pivot),vs,idx
    assert offset==len(data)
def info(key):
    np.set_printoptions(precision=3,suppress=True)
    print(key)
    for i,pivot,v,indices in parts(key):
        p=v['p']+pivot
        print(f'{i:2d} {len(indices)//3:6d} tris',pivot,p.min(axis=0),p.max(axis=0))
        if key=='vela' and i in [3,7]:
            for k in np.unique(v['m'][:,0]):
                a=p[v['m'][:,0]==k]-pivot
                print(f'{k:3d}',a.min(axis=0),a.max(axis=0))
if __name__=='__main__':
    for key in sys.argv[1:]:info(key)
