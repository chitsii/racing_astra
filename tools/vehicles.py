"""Build the three car meshes. +X forward, +Y up, +Z driver's right."""
from geometry import SRC,OUT,Model,Image
from scipy.interpolate import PchipInterpolator as Curve
import numpy as np
from math import sin,cos,pi
import struct,zlib,sys
from collections import defaultdict

# vertex layout shared with src/mesh.rs
vertex=np.dtype([('p','3f4'),('n','3f4'),('t','2f4'),('c','4u1'),('m','4u1')])
def rgb(c):return [(c>>16)&255,(c>>8)&255,c&255]
def mat(c=0x24272b,metal=.0,rough=.5,kind=0,tex=0):return (c,[kind,tex,round(metal*255),round(rough*255)])
paint=mat(0xffffff,.49,.25,1)
trim=mat(0x292c30,.61,.26,2)
dark=mat(0x101014,.07,.46)
rubber=mat(0x18191a,.015,.72)
glass=mat(0x192935,.01,.092,3)
tail=mat(0xed0b13,.18,.19,4)
beam=mat(0xe8f7ff,.15,.11,5)
accent=mat(0xffffff,.22,.35,6)
carbon=mat(0x21242b,.27,.26,7)
drl=mat(0xbfe6ff,.22,.18,8)
plate=mat(0xffffff,.16,.24,9,0)
chrome=mat(0xbfc2c6,.968,.162,2)
silver=mat(0x979ca7,.87,.27,2)
graphite=mat(0x40434a,.83,.29,2)
red=mat(0x800007,.2,.17,2)
tyre=mat(0x1f2020,.012,.75,24)
redline=mat(0xff2908,.22,.2,4,1)
vents=mat(0x18191c,.47,.38,27)
screen=mat(0x01080e,.13,.19,25)
navigation=mat(0x07111a,.13,.23,25,1)
alcantara=mat(0x23262c,.023,.826,39)
upholstery=mat(0x343942,.045,.497,39)
gunmetal=mat(0x4f525b,.76,.29,2)
pearl=mat(0xd5dce4,.231,.427)
cyan=mat(0x33c1ff,.055,.219,16,1)
def norm(a):return a/np.maximum(np.linalg.norm(a,axis=-1,keepdims=True),1e-8)
def array(p):return np.array(p,dtype=float)
def grid_idx(h,w):
    a=np.arange(w*h).reshape(h,w)[:-1,:-1].flatten()
    return (a[:,None]+np.array([[0,w,1,1,w,w+1]])).reshape(-1,3)
class Body:
    def __init__(self):
        self.mesh=defaultdict(list)
        self.pivots=np.zeros((11,3))
        self.group=0
    def add(self,p,n,idx,m,uv=None,ao=1.,g=None):
        if m[1][0]==3:g=1
        p=np.asarray(p).reshape(-1,3)
        vs=np.empty(len(p),dtype=vertex)
        vs['p']=p;vs['n']=np.asarray(n).reshape(-1,3)
        vs['t']=np.asarray(uv).reshape(-1,2) if uv is not None else 0
        vs['c'][:,:3]=rgb(m[0]);vs['c'][:,3]=np.clip(np.asarray(ao).reshape(-1)*255.,0,255)
        vs['m']=m[1]
        self.mesh[g if g is not None else self.group].append((vs,np.asarray(idx).reshape(-1,3)))
    def quad(self,p,m,g=None,uv=None):
        p=array(p)
        n=norm(np.cross(p[1]-p[0],p[3]-p[0]))
        self.add(p,n,[[0,1,2],[2,3,0]],m,uv or [[0,0],[1,0],[1,1],[0,1]],g=g)
    def box(self,pos,dims,m,rot=None):
        corners=array([[(i>>j)&1 for j in range(3)] for i in range(8)])-.5
        p=corners*array(dims)
        if rot is not None:p=p@rot.T
        p+=pos
        for ids in ([0,2,3,1],[4,5,7,6],[0,1,5,4],[2,6,7,3],[0,4,6,2],[1,3,7,5]):
            self.quad(p[ids],m)
    def sheet(self,p,m,flip=False,uv=None,ao=1.):
        p=array(p);i,j=p.shape[:2]
        dx,dy=np.gradient(p,axis=(0,1))
        n=norm(np.cross(dx,dy))
        if uv is None:uv=np.stack(np.meshgrid(np.linspace(0,1,j),np.linspace(0,1,i)),axis=2)
        ids=grid_idx(i,j)
        if flip:n=-n;ids=ids[:,::-1]
        self.add(p,n,ids,m,uv,ao)
    def pipe(self,pts,r,m,sides=10):
        p=array(pts)
        axis=norm(np.gradient(p,axis=0))
        ref=np.eye(3)[np.argmin(abs(axis).mean(axis=0))]
        ax=norm(np.cross(axis,ref));ay=np.cross(axis,ax)
        th=np.linspace(0,2*pi,sides+1)
        n=ax[:,None,:]*np.cos(th)[None,:,None]+ay[:,None,:]*np.sin(th)[None,:,None]
        geom=p[:,None,:]+n*np.asarray(r).reshape(-1,1,1)
        self.add(geom,n,grid_idx(len(p),sides+1),m)
    def ellipsoid(self,center,scale,m,num=28):
        u,v=np.meshgrid(np.linspace(-pi,pi,num+1),np.linspace(-pi*.5+.0001,pi*.5-.0001,num//2+1))
        q=np.stack((np.cos(u)*np.cos(v),np.sin(v),np.sin(u)*np.cos(v)),axis=2)
        self.add(q*scale+center,norm(q/scale),grid_idx(*q.shape[:2]),m)
    def write(self,filename):
        if filename!='wheels.car':
            from undertray import chassis
            chassis(self,filename.split('.')[0])
        blob=bytearray()
        count=0
        for i in range(11):
            vs,ix=[],[];offset=0
            for verts,indices in self.mesh[i]:
                vs.append(verts);ix.append(indices+offset);offset+=len(verts)
            mesh=np.concatenate(vs) if vs else np.empty(0,dtype=vertex)
            index=np.concatenate(ix).astype('u4') if ix else np.empty(0,dtype='u4')
            count+=index.size//3
            mesh['p']-=self.pivots[i]
            blob.extend(struct.pack('<3f2I',*self.pivots[i],len(mesh),index.size))
            blob.extend(mesh.tobytes())
            blob.extend(index.tobytes())
        print(filename, count, 'triangles',flush=True)
        (OUT/filename).write_bytes(zlib.compress(blob,6))

def rot(axis,a):
    r=np.eye(3)
    i,j=(axis+1)%3,(axis+2)%3
    r[i,i]=r[j,j]=cos(a);r[i,j]=-sin(a);r[j,i]=sin(a)
    return r

def aero(body,x,h,w,base):
    """Twin-plane swan-neck wing, end plates, stanchions and fasteners."""
    for side in [-1,1]:
        s=side
        z=s*w*.52
        body.pipe([[x+.21,base,z],[x+.12,h-.12,z],[x-.025,h+.035,z],[x-.09,h+.021,z]],[.034,.023,.021,.016],carbon,8)
        body.pipe([[x+.06,base-.08,z],[x+.075,h-.10,z],[x-.026,h+.031,z]],.014,graphite)
        plate_points=[[x-.205,h+.09,s*w],[x+.145,h+.024,s*w],[x+.12,h-.086,s*w],[x-.145,h-.057,s*w]]
        body.quad(plate_points,carbon)
        body.pipe(plate_points+plate_points[:1],.008,trim)
        body.pipe([[x-.173,h+.067,s*(w+.004)],[x+.129,h+.012,s*(w+.004)]],.009,accent)
        for r in [0,.075]:body.ellipsoid([x-.1+r,h+.009,s*(w+.005)],[.008,.008,.006],chrome,8)
    z=np.linspace(-w,w,30)
    for k in range(2):
        hh=h+k*.045
        x0=x-k*.125
        wing=np.array([[[x0+xx+.035*(zz/w)**2,hh+y+.037*(zz/w)**2,zz] for zz in z] for xx,y in [(-.124,.008),(-.02,-.019),(.115,-.017),(.136,-.004),(.115,.004),(-.02,.004),(-.124,.019),(-.124,.008)]])
        if k==1:wing[:,:,0]=x0+(wing[:,:,0]-x0)*.50
        body.sheet(wing,carbon if k==0 else trim)
    body.pipe([[x-.19+.035*(zz/w)**2,h+.059+.037*(zz/w)**2,zz] for zz in z],.006,accent)

def exhaust(b,x,y,z,rad=.061):
    pos=np.linspace(0,2*pi,41)
    p=[[[x+dx,y+r*sin(a),z+r*cos(a)] for a in pos] for dx,r in [(.16,rad),(.006,rad),(-.004,rad*.97),(-.005,rad*.88),(.033,rad*.87)]]
    b.sheet(p,chrome)
    b.sheet([p[-1],[[x+.09,y+rad*.85*sin(a),z+rad*.85*cos(a)] for a in pos],[[x+.091,y,z] for a in pos]],dark)

def license_plate(b,x,y):
    b.box([x+.013,y,0],[.027,.162,.486],graphite)
    b.quad([[x-.003,y+.069,-.229],[x-.003,y+.069,.229],[x-.003,y-.069,.229],[x-.003,y-.069,-.229]],plate)
    for z in [-.208,.208]:
        b.ellipsoid([x-.006,y+.035,z],[.004,.004,.004],silver,8)
def concept():
    model=Model(SRC/'concept.glb')
    b=Body()
    ao=np.array(model.image(2))[:,:,0]/255.
    mt=[dark,glass,trim,dark,rubber,silver,accent,trim,screen,plate,carbon,paint,red,tail,beam,chrome,mat(0xf44817,.26,.31),silver,rubber,tyre,chrome,graphite]
    b.pivots[2]=[.753,.645,0]
    k=0
    for name,i,p,n,ids,attrs in model.parts:
        g=0
        if name in ['License Plate','InteriorSteeringEmblem','Axles']:continue
        if 'InteriorSteering' in name and ('Wheel' in name or 'Handle' in name):continue
        if i==1:g=1
        if 16<=i<=21:
            if 'Wheel' in name:k={'FrontL':0,'FrontR':1,'RearL':2,'RearR':3}[name[5:11] if 'Front' in name else name[5:10]]
            g=(7 if i==16 else 3)+k
            pivot=np.array([[.97549,.383759,1.48568],[-.976675,.383759,1.483969],[.98251,.383759,-1.314062],[-.981705,.383759,-1.314062]])[k]
            if k<2:
                p=(p-pivot)@rot(1,pi/6).T+pivot
                n=n@rot(1,pi/6).T
            pivot=pivot[[2,1,0]]*[1,1,-.946]-[.19,0,0]
            b.pivots[g]=pivot
        p=p[:,[2,1,0]]*[1,1,-.946]-[.19,0,0]
        n=norm(n[:,[2,1,0]]*[1,1,-1/.946])
        shadow=1.
        if 'TEXCOORD_1' in attrs:
            st=attrs['TEXCOORD_1']
            shadow=ao[(st[:,1]*ao.shape[0]).astype(int)%ao.shape[0],(st[:,0]*ao.shape[1]).astype(int)%ao.shape[1]]
            shadow=0.17+0.83*shadow**1.35
        material=mt[i] if i<len(mt) else dark
        if i==16:material=(material[0],[42,*material[1][1:]])
        if i==17:material=(material[0],[43,*material[1][1:]])
        if i in (20,21):material=(material[0],[41,*material[1][1:]])
        if name in ('InteriorDashSides','InteriorSteeringDash'):material=carbon
        b.add(p,n,ids,material,attrs.get('TEXCOORD_0'),shadow,g)
    # race conversion
    vela_aero(b)
    b.box([1.011,.783,0],[.049,.167,.419],carbon)
    b.box([.986,.783,0],[.007,.158,.402],gunmetal)
    b.quad([[.981,.855,-.191],[.981,.855,.191],[.981,.714,.191],[.981,.714,-.191]],screen)
    b.box([.984,.872,0],[.073,.012,.418],alcantara)
    for sign in [-1,1]:
        b.pipe([[.741,.72,.17*sign],[.897,.757,.293*sign],[1.047,.83,.714*sign]],.004,accent)
        b.pipe([[.741,.708,.17*sign],[.897,.745,.293*sign],[1.047,.818,.714*sign]],.002,gunmetal)
        b.pipe([[.773,.618,.31*sign],[.908,.62,.41*sign],[.95,.592,.56*sign]],.009,chrome)
        b.box([.968,.729,.369*sign],[.131,.106,.178],alcantara,rot(1,-sign*.32))
        vent(b,.902,.733,.343*sign,.081,.037,-sign*.32)
        b.pipe([[.741,.583,.193*sign],[.872,.577,.274*sign],[.982,.589,.314*sign]],.057,carbon,12)
        b.pipe([[.779,.62,.303*sign],[.954,.592,.517*sign]],.018,trim,12)
        b.pipe([[.95,.592,.56*sign],[1.085,.706,.636*sign]],.008,chrome)
        for j in range(4):
            p=array([.764,.608,.217*sign])+[.036*j,0.,.022*j*sign]
            b.pipe([p,p-[.024,.006,0]],.018,carbon)
            b.pipe([p-[.024,.006,0],p-[.026,.006,0]],.016,gunmetal)
            b.ellipsoid(p-[.027,.005,0],[.004,.014,.014],rubber,12)
            b.box(p-[.031,.004,0],[.002,.002,.011],cyan if j==0 else pearl)
    # Central driving position with a short-ratio, flat-top endurance yoke.
    hub=b.pivots[2]
    b.group=2
    b.pipe([hub+[.095,0,0],hub-[.039,0,0]],[.084,.071],trim,32)
    b.ellipsoid(hub,[.039,.068,.095],carbon)
    outline=[[-.006,.109,-.087],[-.006,.109,.087],[-.004,.098,.129],[0,.066,.152],[0,0,.154],
             [.004,-.069,.151],[.005,-.105,.111],[.009,-.117,.06],[.009,-.117,-.06],[.005,-.105,-.111],
             [.004,-.069,-.151],[0,0,-.154],[0,.066,-.152],[-.004,.098,-.129],[-.006,.109,-.087],[-.006,.109,.087]]
    b.pipe(hub+outline,.0185,alcantara,16)
    b.pipe([hub+[-.006,.109,-.008],hub+[-.006,.109,.008]],.019,accent,16)
    for sign in [-1.,1.]:
        b.pipe([hub+[0.,.032,.019*sign],hub+[0.,.021,.111*sign],hub+[0.,.012,.144*sign]],[.033,.028,.023],carbon)
        b.pipe([hub+[0.,0,.041*sign],hub+[0.,-.102,.084*sign]],[.028,.014],graphite)
    rim(b,hub)
    driver(b,.061,0.,.96)
    aero(b,-1.971,1.184,.985,.79)
    license_plate(b,-2.136,.325)
    for s in [-1,1]:
        for z in [.609,.752]:exhaust(b,-2.14,.243,z*s)
        b.pipe([[-2.105,.203,s*.886],[-2.14,.162,s*.653],[-2.15,.155,s*.33]],.014,accent)
        b.pipe([[-2.08,.351,s*.492],[-2.106,.35,s*.57],[-2.079,.347,s*.862]],.013,tail)
        b.pipe([[1.06,.171,s*.99],[.75,.157,s*1.046],[-.75,.157,s*1.073],[-1.,.195,s*1.055]],.012,accent)
    for z in np.linspace(-.48,.48,7):b.box([-1.95,.14,z],[.48,.123,.018],carbon,rot(2,.19))
    b.box([-2.11,.202,0],[.075,.043,.145],tail)
    b.write('vela.car')

def wheels(b,axles,sport,design=0):
    from wheelwork import set_stock
    set_stock(b,axles,sport,design)
def vent(b,x,y,z,hw,hh,angle=0.):
    # A recessed grille with anodised frame, thumbwheel and adjustable louvres.
    R=rot(1,angle)
    def p(offset):return array([x,y,z])+R@array(offset)
    b.box(p([0.,0.,0.]),[.054,2*hh+.015,2*hw+.014],trim,R)
    b.box(p([-.028,0.,0.]),[.006,2*hh+.005,2*hw+.005],silver,R)
    b.box(p([-.032,0.,0.]),[.008,2*hh,2*hw],dark,R)
    for i in range(5):
        b.box(p([-.037,(i-2)*hh*.363,0.]),[.009,.0036,1.955*hw],gunmetal,R)
    b.box(p([-.04,0.,hw*.17]),[.008,hh*1.59,.005],trim,R)
    b.box(p([-.046,0.,hw*.17]),[.012,.013,.032],graphite,R)
    b.box(p([-.053,0.,hw*.17]),[.002,.003,.023],chrome,R)
def rim(b,pivot):
    b.group=2
    # Paddle shifters, button pods and seams move with the wheel.
    for s in [-1,1]:
        b.box(pivot+[.048,.015,.117*s],[.009,.132,.034],gunmetal,rot(0,-s*.127))
        b.box(pivot+[.042,.058,.117*s],[.002,.002,.016],pearl)
        if s>0:b.box(pivot+[.042,.058,.117*s],[.002,.017,.002],pearl)
        b.box(pivot+[-.012,.004,.094*s],[.032,.065,.067],carbon,rot(0,s*.122))
        for j in range(4):
            p=pivot+[-.032,.021-.026*(j//2),(.082+.025*(j%2))*s]
            b.pipe([p,p+[-.006,0.,0.]],.0105,trim,10)
            b.ellipsoid(p+[-.006,0.,0.],[.0039,.009,.009],[accent,gunmetal,graphite,pearl][j],10)
    b.pipe([pivot+[-.042,0.,0.],pivot+[-.049,0.,0.]],.039,gunmetal,24)
    b.ellipsoid(pivot+[-.049,0.,0.],[.006,.036,.036],carbon,20)
    for t in [-.004,.009]:
        b.pipe([pivot+[-.055,-.012,t-.016],pivot+[-.055,.014,t]],.003,accent,5)
    b.pipe([pivot+[-.055,.011,.009],pivot+[-.055,-.012,.022]],.003,accent,5)
    b.group=0
def dash(b,offset,sport):
    b.group=0
    for s in [-1,1]:
        b.ellipsoid([-.38+offset,.641,s*.43],[.126,.428,.237],trim)
        b.ellipsoid([-.42+offset,1.0,s*.43],[.104,.115,.141],rubber)
        b.ellipsoid([-.075+offset,.422,s*.43],[.325,.113,.235],rubber)
        for z in [-.15,.15]:b.pipe([[-.36+offset,.814,s*.43+z],[-.12+offset,.408,s*.43+.65*z]],.029,accent)
    b.box([.611+offset,.634,0],[.324,.336,1.634],alcantara)
    b.ellipsoid([.736+offset,.782,0],[.311,.092,.838],alcantara,52)
    # Wraparound dash, sun cowl, centre stack and inset LCDs.
    z=np.linspace(-.828,.824,78)
    def path(x,y):
        return [[x+offset+.111*(1-(t/.844)**2),y+.024*sin(t*5.),t]for t in z]
    b.sheet([path(.354,.644),path(.353,.803),path(.361,.828),path(.409,.857),path(.654,.858)],alcantara)
    b.pipe(path(.351,.797),.0055,gunmetal)
    b.pipe(path(.351,.765),.0032,accent)
    b.pipe(path(.383,.854),.0019,pearl,5)
    height=.771 if sport else .794
    b.box([.481+offset,height,-.396],[.136,.204,.474],carbon)
    b.box([.414+offset,height,-.396],[.009,.187,.455],gunmetal)
    b.box([.409+offset,height,-.396],[.008,.181,.449],rubber)
    b.quad([[.404+offset,height+.082,-.612],[.404+offset,height+.082,-.18],
            [.404+offset,height-.082,-.18],[.404+offset,height-.082,-.612]],screen)
    b.box([.44+offset,height+.104,-.396],[.143,.019,.48],alcantara)
    for s in [-1,1]:
        b.box([.44+offset,height,-.396+s*.235],[.115,.203,.013],alcantara)
    b.box([.443+offset,.725,.006],[.126,.252,.277],carbon)
    b.box([.38+offset,.729,.006],[.006,.238,.268],gunmetal)
    b.box([.377+offset,.729,.006],[.006,.231,.263],rubber)
    b.quad([[.373+offset,.835,-.116],[.373+offset,.835,.128],[.373+offset,.622,.128],[.373+offset,.622,-.116]],navigation)
    b.box([.331+offset,.532,0],[.816,.135,.291],carbon)
    for j in range(5):
        p=array([.352+offset,.562,.056*(j-2)])
        b.pipe([p,p+[-.029,0,0]],.022,gunmetal,14)
        b.ellipsoid(p+[-.031,0,0],[.009,.019,.019],rubber,12)
        b.box(p+[-.04,.004,0],[.002,.003,.016],cyan if j==0 else pearl)
    for s in [-1,1]:
        vent(b,.402+offset,.737,.721*s,.074,.048,.235*s)
        b.box([.14+offset,.834,.813*s],[1.361,.085,.077],alcantara)
        b.box([.033,.713,.802*s],[1.481,.251,.065],upholstery)
        b.pipe([[-.51,.814,.766*s],[.071,.809,.766*s],[.299,.818,.77*s],[.47,.824,.786*s]],.007,gunmetal)
        b.pipe([[-.51,.784,.766*s],[.071,.779,.766*s],[.299,.788,.77*s],[.47,.794,.786*s]],.003,accent)
        b.ellipsoid([.307+offset,.876,.786*s],[.083,.051,.044],rubber,16)
    vent(b,.438+offset,.731,.236,.08,.032)
    pivot=array([.219+offset,.618 if sport else .638,-.405])
    b.group=2;b.pivots[2]=pivot
    b.pipe([pivot+[-.023*sin(a),np.clip(.149*sin(a),-.121,.137 if sport else .146),.154*cos(a)] for a in np.linspace(0,2*pi,65)],.0176,alcantara)
    b.ellipsoid(pivot,[.038,.055,.07],upholstery)
    for a in [pi,0,-pi*.5]:b.pipe([pivot,pivot+[0,.138*sin(a),.151*cos(a)]],[.022,.015],graphite)
    b.box(pivot+[-.024,.137 if sport else .146,0],[.036,.036,.009],accent)
    rim(b,pivot)
def coupe(sport):
    b=Body()
    wheel_x=[1.384,-1.376] if sport else [1.319,-1.331]
    length=2.266 if sport else 2.21
    overhang=.17 if sport else .116
    xs=[-1.,-.943,-.85,-.64,-.49,-.3,-.1,.11,.36,.58,.7,.85,.97,1.]
    half=Curve(xs,[.899,.96,1.0,1.025,.995,.973,.952,.944,.972,1.006,1.005,.978,.932,.882] if sport else [.869,.945,.973,.998,.979,.953,.944,.941,.955,.981,.985,.969,.912,.87])
    ridge=Curve(xs,[.795,.859,.878,.911,.909,.878,.853,.834,.863,.874,.849,.757,.609,.553] if sport else [.86,.916,.941,.93,.925,.919,.906,.901,.894,.883,.877,.821,.724,.682])
    bonnet=Curve(xs,[.776,.871,.906,.898,.884,.885,.884,.884,.864,.773,.716,.668,.597,.551] if sport else [.868,.92,.955,.932,.94,.949,.95,.953,.913,.83,.807,.789,.736,.697])
    arches=np.unique(np.sort(np.concatenate([np.linspace(-length,length,159)]+[wx+np.cos(np.linspace(-pi*.19,pi*1.19,97))*.402 for wx in wheel_x])))
    arches=arches[np.diff(arches,prepend=-20)>1e-5]
    widths=half(arches/length)
    crown=ridge(arches/length)
    arch_d=np.minimum(abs(arches-wheel_x[0]),abs(arches-wheel_x[1]))
    base=0.154+0.037*(abs(arches)/length)**3
    lower=np.where(arch_d<.4,.352+np.sqrt(np.maximum(0,.4**2-arch_d**2)),np.maximum(base,.352-12*(arch_d-.4)))
    def end_taper(x,k):return x*(1.-(overhang/length)*np.abs(x/length)**7*np.abs(k)**3.1)
    def top(x,t):
        cx=bonnet(x/length)
        shoulder=ridge(x/length)
        bulge=.033*np.exp(-((t-.752)/.12)**2)+.013*np.cos(t*3.)
        y=cx+(shoulder-cx)*np.minimum(1.,(t/.94)**2.5)+bulge
        return y
    for s in [-1,1]:
        profiles=[]
        for blend,adj in [(0.,-.051),(.043,-.028),(.097,-.019),(.29,-.055),(.535,-.039),(.71,-.016),(.844,0.),(.942,-.006),(.993,-.026),(1.,-.043)]:
            cut=np.clip((arch_d-.39)*4.,0.,1.)
            w=widths+adj*(.28+cut*.72)-.017*(1.-cut)*blend
            x=end_taper(arches,w/widths)
            y=lower+(top(arches,.955)-lower)*blend
            profiles.append(np.stack((x,y,s*w),axis=1))
        for k in np.linspace(.93,0.,28):
            z=widths*k
            profiles.append(np.stack((end_taper(arches,k),top(arches,k),s*z),axis=1))
        b.sheet(profiles,paint,s>0)
        verts,tri=b.mesh[0].pop()
        center=verts['p'][tri].mean(axis=1)
        mask=(abs(center[:,2])<.808)&(center[:,0]>-1.166)&(center[:,0]<( .824 if sport else .928))
        b.mesh[0].append((verts,tri[~mask]))
        b.box([-.13,.587,s*.821],[2.01,.576,.054],rubber)
        b.pipe([[-1.,.866,s*.807],[.394,.85,s*.807],[.873,.812,s*.807]],.015,trim)
        for wx in wheel_x:
            aa=np.linspace(0.,pi,62)
            centres=np.stack((wx+np.cos(aa)*.4,.352+np.sin(aa)*.4,s*(half((wx+np.cos(aa)*.4)/length)-.006)),axis=1)
            b.pipe(centres,.017,paint,10)
            b.pipe(centres-[0,0,s*.006],.019,trim,8)
            b.sheet([centres,centres-[0,0,s*.265]],rubber)
        # recessed door trim and side skirt
        b.pipe([[-.946,.253,s*.93],[-.728,.183,s*.966],[.73,.176,s*.966],[.92,.216,s*.94]],[.036,.031,.027,.037],carbon)
        b.pipe([[-.936,.219,s*.958],[-.716,.157,s*.978],[.72,.157,s*.978],[.909,.196,s*.957]],.008,accent,8)
        b.pipe([[-.752,.865,s*.952],[-.762,.701,s*.968],[-.789,.45,s*.919],[-.737,.252,s*.916],[.592,.241,s*.922],[.72,.296,s*.932],[.768,.77,s*.97],[.72,.865,s*.95]],.0033,trim,6)
        b.box([-.523,.747,s*.956],[.145,.023,.023],graphite)
        b.pipe([[.548,.925,s*.744],[.553,.925,s*.973]],[.035,.021],carbon)
        b.ellipsoid([.532,.96,s*1.028],[.104,.055,.134],paint)
        b.ellipsoid([.473,.966,s*1.029],[.053,.049,.107],rubber)
        # Slight toe-in makes the mirror readable from the driver's seat.
        def shell(q):
            return [.404+s*.017*cos(q),.966+.043*sin(q),s*1.029+.101*cos(q)]
        rimline=[shell(q)for q in np.linspace(0,2*pi,33)]
        b.pipe(rimline,.0055,graphite,7)
        theta=np.linspace(0,2*pi,33)
        b.add([shell(a)for a in theta]+[[.403,.966,s*1.029]],[-1.,0.,s*.16],
              [[33,j,j+1]for j in range(32)],mat(0xa1b1b5,.98,.06,37,int(s>0)),
              [[.5+.5*cos(q),.5-.5*sin(q)]for q in theta]+[[.5,.5]])
        b.pipe([[.55,.954,s*1.157],[.606,.949,s*1.115],[.625,.947,s*1.004]],.006,drl,8)
        # sculpted lower side cooling inlet
        if sport:
            b.quad([[-.87,.603,s*.978],[-.48,.544,s*.957],[-.69,.274,s*.935],[-.892,.198,s*.946]],carbon)
            b.pipe([[-.87,.605,s*.981],[-.492,.54,s*.956],[-.696,.268,s*.945]],.014,trim)
    # cockpit, curved swept glasshouse
    shift=-.117 if sport else .016
    roof_h=1.286 if sport else 1.38
    y0=.843 if sport else .897
    for s in [-1,1]:
        def cabin(a,q):
            # rear edge -> front edge / shoulder -> centreline
            coords=np.array([[-1.813+shift-.01*q,.822-q*.06,.78*(1-q)],
                        [-.743+shift+.06*q,roof_h-.052+.051*q,.678*(1-q)],
                        [.213+shift+.052*q,roof_h-.033+.043*q,.677*(1-q)],
                        [1.083+shift+.116*q,y0-.024,.808*(1-q)]])
            if not sport:
                coords[0]=[-1.47+shift-.14*q,.89,.786*(1-q)]
                coords[1,0]=-.814+shift
                coords[2,0]=.302+shift+.05*q
            k=min(2,int(a));t=a-k
            p=coords[k]*(1-t)+coords[k+1]*t
            p[1]+=sin(t*pi)*[.029,.037,.02][k]+q*(1-q)*.067
            p[2]*=s
            return p
        for a in range(3):
            for q0,q1,m in [(0.,.06,paint),(.06,1.,glass if a!=1 else (carbon if sport else paint))]:
                pts=[[cabin(a+x,q) for q in np.linspace(q0,q1,22)] for x in np.linspace(0.,1.,19)]
                b.sheet(pts,m,s<0)
                if a==1 or q0==0.:
                    liner=array(pts)-[.008,.019,s*.013]
                    b.sheet(liner,alcantara,s>0)
        # The windscreen surround is inset so that no painted faces protrude into the cabin.
        path=array([cabin(a,0.)for a in np.linspace(1.87,3.,29)])-[.034,.012,s*.022]
        b.pipe(path,.041,alcantara,12)
        b.pipe(path+[.004,.002,-s*.043],.007,rubber,8)
        b.pipe(path+[-.042,.003,0.],.0017,upholstery,6)
        b.pipe([cabin(2.,q)-[.014,.023,0.] for q in np.linspace(0,1,20)],.019,rubber)
        b.pipe([cabin(3.,q)-[.014,.009,0.] for q in np.linspace(0,1,20)],.027,rubber)
        # door window belt, gloss black pillars
        upper=[cabin(a,0.) for a in np.linspace(.24,2.98,54)]
        belt=[[p[0],y0-.01,.851*s] for p in upper]
        b.sheet([belt,upper],glass)
        b.sheet([[[p[0],p[1]-.057,s*.927] for p in belt],belt],paint)
        b.pipe(belt,.016,trim)
        b.pipe(upper,.021,paint)
        for i in [0,16,53]:b.pipe([belt[i],upper[i]],.024,trim)
        triangle=[cabin(0.,0.),[cabin(0.,0.)[0],y0-.08,s*.86],belt[9],upper[9]]
        b.quad(triangle,paint)
        b.pipe([[.152+shift,roof_h-.044,.675*s],[.37+shift,roof_h-.092,.706*s],[1.+shift,y0,s*.795]],.029,paint)
    b.sheet([[[-length+.16,.15,z],[length-.161,.15,z]] for z in [-.897,.897]],rubber)
    # front and rear. Interpolated into the cross-section above.
    def face_pos(sign,y,z,d=0.):
        w=float(half(sign))
        return [sign*(length-overhang*(abs(z)/w)**3.1+d),y,z]
    def strip(sign,profile,m,w):
        b.sheet([[face_pos(sign,height,z,depth) for z in np.linspace(-w,w,61)]for height,depth in profile],m)
    for sign in [-1,1]:
        w=float(half(sign))
        b.sheet([[face_pos(sign,top(sign*length,abs(z)/w),z,.001) for z in np.linspace(-w,w,61)],
                 [face_pos(sign,.16,z,0.)for z in np.linspace(-w,w,61)]],paint)
        strip(sign,[(.193,.005),(.144,.036),(.129,.062),(.105,.049)],carbon,w+.04)
        strip(sign,[(.124,.063),(.137,.062)],accent,w+.04)
        strip(sign,[(.184,.015),(.266,.027),(.384,.011)],vents,.794)
        for s in [-1,1]:
            for k in range(3):b.pipe([face_pos(sign,.208+.051*k,z*s,.028) for z in np.linspace(.416,.757,14)],.008,graphite)
    # Heavy rear diffuser, LED signature, exhausts and wing.
    yh=.647 if sport else .717
    strip(-1,[(yh-.125,.005),(yh-.104,.02),(yh+.056,.021),(yh+.083,.006)],trim,.854)
    strip(-1,[(yh-.069,.026),(yh+.034,.028)],red,.799)
    strip(-1,[(yh-.02,.034),(yh-.007,.034)],tail,.776)
    strip(-1,[(.15,.083),(.253,.047),(.274,.028)],carbon,.79)
    for s in [-1,1]:
        if sport:
            for z0 in np.linspace(.404,.745,13):
                b.pipe([face_pos(-1,yh+.017,s*z0,.042),face_pos(-1,yh-.053,s*(z0+.031),.04)],.005,tail,7)
        else:
            for z0 in [.497,.695]:
                for rr in [.072,.058]:
                    b.pipe([face_pos(-1,yh-.009+rr*sin(a),s*(z0+rr*cos(a)),.049) for a in np.linspace(0,2*pi,42)],.009,tail,8)
        for z in [.554,.695]:
            exhaust(b,-length+.009,.254,z*s)
        for z in [.125,.289,.418]:b.box([-length+.035,.157,z*s],[.32,.135,.014],carbon,rot(2,.21))
        # front lights
        points=[[face_pos(1,h,s*z,.035) for z in np.linspace(.353,.83,32)]for h in [.431,.464,.527]]
        b.sheet(points,trim)
        for yh1 in [.469,.515]:
            b.pipe([face_pos(1,yh1+.015*(z-.4),s*z,.046) for z in np.linspace(.384,.803,23)],.009 if yh1<.5 else .014,beam)
        for z in [.48,.56,.64,.72]: b.ellipsoid(face_pos(1,.484,z*s,.044),[.016,.021,.023],drl,10)
        b.pipe([face_pos(-1,yh+.098,z*s,.01) for z in np.linspace(.08,.83,19)],.009,graphite)
    license_plate(b,-length-.036,.423)
    strip(1,[(.351,.036),(.47,.028),(.494,.016)],vents,.32)
    strip(-1,[(yh+.108,.025),(yh+.168,.085),(yh+.176,.073)],carbon,.894)
    if not sport:aero(b,-2.051,1.157,.959,.854)
    else:
        b.pipe([[-length+.14*(abs(z)/.9)**3-.077,.831,z]for z in np.linspace(-.9,.9,40)],.011,accent)
    dash(b,shift,sport); wheels(b,wheel_x,sport)
    driver(b,-.165+shift,-.415,1.012 if sport else 1.084)
    b.box([.833+shift,.771,0],[.365,.105,1.579],alcantara)
    b.write('lynx.car' if sport else 'roku.car')
def driver(b,x,z,y):
    helm=mat(0x343843,.36,.224,31)
    visor=mat(0x192c42,.61,.121,31)
    suit=mat(0x151924,.04,.668,31)
    badge=mat(0xe3ebfa,.13,.316,31)
    b.ellipsoid([x,y,z],[.146,.153,.137],helm)
    b.ellipsoid([x+.048,y+.01,z],[.116,.062,.137],visor)
    b.ellipsoid([x+.021,y-.07,z],[.131,.018,.132],badge)
    b.ellipsoid([x-.02,y-.341,z],[.128,.256,.209],suit)
    for s in [-1,1]:
        elbow=[x+.195,y-.4,z+s*.244]
        b.pipe([[x,y-.206,z+s*.166],elbow],[.065,.061],suit)
        wrist=b.pivots[2]+[-.047,-.024,.158*s]
        arm=[array(elbow)*(1-u)+wrist*u for u in np.linspace(0.,1.,10)]
        b.pipe(arm,np.linspace(.061,.039,10),mat(0x282d38,.022,.82,38),12)
        v=b.mesh[0][-1][0]
        v['t'][:,0]=np.repeat(np.linspace(0.,1.,10),13)
        b.pipe([[x+.065,y-.17,z+s*.111],[x+.1,y-.386,z+s*.086]],.019,mat(0xe44518,.05,.42,31))
        b.group=2
        p=b.pivots[2]+[-.012,.004,.155*s]
        b.ellipsoid(p,[.041,.051,.036],upholstery,24)
        b.ellipsoid(p+[-.027,.002,.002*s],[.024,.042,.031],alcantara,16)
        for j in range(4):
            f=p+[.006,.031-.02*j,.014*s]
            b.pipe([f+[-.026,0.,.004*s],f+[.006,0.,.01*s],f+[.032,0.,0.],f+[.031,0.,-.019*s]],
                   [.011,.012,.011,.007],upholstery,8)
            b.ellipsoid(f+[-.033,.002,.002*s],[.007,.008,.008],rubber,8)
        b.pipe([p+[-.021,.012,-.013*s],p+[-.014,.033,-.023*s],p+[.003,.044,-.02*s]],
               [.018,.016,.011],alcantara,12)
        b.pipe([p+[-.043,-.006,-.016*s],p+[-.053,.019,.002*s],p+[-.042,.033,.018*s]],.0028,pearl,6)
        b.pipe([p+[-.042,-.017,-.016*s],p+[-.052,.006,.002*s],p+[-.041,.023,.018*s]],.0028,accent,6)
        b.pipe([wrist+[-.035,-.013,.006*s],wrist+[.021,.008,0.]],.042,upholstery)
        b.pipe([wrist+[-.019,-.007,.004*s],wrist+[-.011,-.003,.003*s]],.043,accent,12)
        b.group=0
def vela_aero(b):
    import trimesh
    from trimesh.ray.ray_pyembree import RayMeshIntersector
    from scipy.spatial import cKDTree
    bodies=[trimesh.Trimesh(vertices=a['p'],faces=i,process=False) for a,i in b.mesh[0] if a['m'][0,0] in (1,7)]
    mesh=trimesh.util.concatenate(bodies)
    rays=RayMeshIntersector(mesh)
    def surface(y,z,sign=-1,offset=.009):
        y,z=np.broadcast_arrays(y,z)
        p=np.stack((np.full_like(z,3.7*sign),y,z),axis=-1).reshape(-1,3)
        normal=np.zeros_like(p);normal[:,0]=-sign
        hits,indices,_=rays.intersects_location(p,normal,multiple_hits=False)
        missing=np.ones(len(p),bool);missing[indices]=False
        p[indices,0]=hits[:,0]
        if missing.any():
            p[missing,0]=hits[cKDTree(hits[:,1:]).query(p[missing,1:])[1],0]
        p[:,0]+=offset*sign
        return p.reshape(y.shape+(3,))
    def band(z,upper,lower,sign,offset,m,rows=7):
        frac=np.linspace(0,1,rows)[:,None]
        b.sheet(surface(upper*(1-frac)+lower*frac,z[None,:],sign,offset),m)
    z=np.linspace(-.852,.852,147)
    rise=.05*(abs(z)/.86)**3
    end=np.maximum(abs(z)-.724,0)
    band(z,.717+rise,.487+rise+end*1.66,-1,.008,trim)
    band(z,.662+rise,.599+rise+end*.34,-1,.013,mat(0x450207,.16,.172,2))
    b.pipe(surface(.659+rise,z,-1,.021),.0068,tail,8)
    b.pipe(surface(.717+rise,z,-1,.009),.0056,graphite,8)
    b.pipe(surface(.487+rise+end*1.66,z,-1,.009),.0056,carbon,8)
    z=np.linspace(-.311,.311,40)
    band(z,.602,.494,-1,.026,mat(0xffffff,.16,.3,9,7))
    for side in [-1,1]:
        for i in range(14):
            z=side*(.422+i*.026)
            zz=z+side*np.linspace(0,.024,4)
            yy=np.linspace(.605,.643,4)+.05*(zz/.86)**3*side
            b.pipe(surface(yy,zz,-1,.019),.005,tail,7)
        z=np.linspace(.32,.703,40)*side
        band(z,.596+.047*(abs(z)/.73)**3,.523+.03*(abs(z)/.73)**4,-1,.013,vents)
        # front air intakes and splitter
        z=np.linspace(.48,.867,55)*side
        q=(abs(z)-.48)/.387
        band(z,.396+.091*q,.234+.011*np.sin(q*pi),1,.014,vents)
        b.pipe(surface(.402+.091*q,z,1,.017),.009,trim,7)
        for j in range(3):
            b.pipe(surface(.262+.046*j+.04*q,z,1,.022),.008,graphite,7)
        for z0 in [.15,.205,.26]:
            b.pipe([[-2.163,.193,z0*side],[-2.124,.235,z0*side]],.006,graphite)
    z=np.linspace(-.433,.433,55)
    band(z,.322+.069*(z/.433)**2,.204+.067*(z/.433)**2,1,.018,vents)
    b.pipe(surface(.177+.053*(z/.433)**2,z,1,.04),.019,carbon,7)
    b.pipe(surface(.331+.069*(z/.433)**2,z,1,.019),.012,trim,7)
    b.pipe(surface(.432+np.array([0,.062,0]),np.array([-.052,0,.052]),1,.009),.009,chrome,8)
if __name__=='__main__':
    concept()
    coupe(False)
    coupe(True)
    from wheelwork import custom
    custom()
