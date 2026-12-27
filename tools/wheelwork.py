"""Wheel and brake mesh library, in metres. X-Y is the radial plane."""
import numpy as np
from math import pi,sin,cos
from vehicles import Body,mat,tyre,rubber,trim,chrome,graphite,carbon,silver,dark,gunmetal,accent,array,rot

disc=mat(0x9a9aa0,.71,.345,43)
caliper=mat(0xd93709,.34,.261,42)
step=pi*2

def color(m):
    return (m[0],[41,*m[1][1:]])

class Hub:
    def __init__(self,b,pivot,side):
        self.b=b
        self.p=pivot
        self.s=side
    def v(self,r,t,w):
        return self.p+array([r*cos(t),r*sin(t),self.s*w])
    def ring(self,profile,m,n=80):
        a=np.linspace(0,step,n+1)
        p=np.array([[r*np.cos(a),r*np.sin(a),np.ones_like(a)*w*self.s]for w,r in profile])
        self.b.sheet(p.transpose(0,2,1)+self.p,m)
    def tyre(self):
        self.ring([(-.123,.267),(-.138,.281),(-.139,.301),(-.135,.325),(-.125,.342),(-.113,.349),(-.086,.352),
                   (.086,.352),(.113,.349),(.125,.342),(.135,.325),(.139,.301),(.138,.281),(.123,.267)],tyre,96)
        for r in [.284,.322]:
            self.ring([(.137,r-.0014),(.14,r),(.137,r+.001)],rubber)
    def brake(self):
        # A stepped two-piece rotor, floating hat, ring and ventilation gap.
        self.ring([(.028,.072),(.028,.219),(.032,.223),(.043,.223),(.044,.217),(.051,.217),(.052,.223),(.061,.222),(.064,.217),(.064,.109),(.063,.081)],disc,80)
        self.ring([(.062,.033),(.062,.101),(.064,.111),(.069,.115),(.07,.109),(.077,.101),(.078,.073),(.085,.064)],gunmetal,64)
        for a in np.arange(12)*step/12:
            self.b.ellipsoid(self.v(.105,a,.076),[.005,.005,.0045],chrome,6)
    def caliper(self):
        b=self.b
        # Six-piston monobloc caliper, retaining bar and bleed screws.
        p=np.array([[self.v(r,pi+.58*t+.057,w)for t in np.linspace(-1,1,17)]for r,w in [
            (.171,.083),(.171,.086),(.177,.094),(.198,.098),(.229,.095),(.241,.089),(.245,.082),(.243,.024),(.24,.018),(.185,.014),(.173,.02)]])
        for i in [0,1,-1,-2]:
            p[:,i]=p[:,i]*(.84 if i in [0,-1] else .98)+p[:,i].mean(axis=0)*(.16 if i in [0,-1] else .02)
        b.sheet(p,caliper)
        for k in [0,-1]:
            xy=p[:,k].mean(axis=0)
            for j in range(len(p)-1):b.quad([p[j,k],p[j+1,k],xy,xy],caliper)
        for a in [-.245,.057,.36]:
            p=self.v(.205,pi+a,.091)
            b.ellipsoid(p,[.027,.023,.011],caliper,10)
        for a in [pi+.397,pi-.281]:
            p=self.v(.222,a,.095)
            b.ellipsoid(p,[.006,.006,.006],silver,8)
        # Etched opposing chevrons on the centre piston.
        p=self.v(.205,pi+.057,.102)
        for j in [-1,1]:
            b.pipe([p+[-.009,j*.013-.009,0],p+[.01,j*.013+.003,0]],.0032,chrome,5)
    def flange(self,finish,lock=False):
        self.ring([(.107,.263),(.123,.276),(.144,.278),(.146,.275),(.145,.269),(.138,.266),(.115,.263),(-.117,.256),(-.137,.261),(-.14,.269),(-.13,.274),(-.12,.268)],finish)
        self.ring([(.146,.273),(.1464,.2754)],chrome)
        self.ring([(.113,.009),(.115,.045),(.107,.072),(.107,.079),(.116,.082),(.124,.078),(.128,.049),(.13,.044),(.13,0)],finish,54)
        self.ring([(.131,0),(.132,.029),(.13,.032)],gunmetal,36)
        self.ring([(.132,.028),(.134,.03)],chrome,36)
        if lock:
            self.ring([(.132,.016),(.142,.02),(.145,.035),(.126,.042)],mat(0x962900,.68,.216),8)
            self.ring([(.146,.014),(.146,.019)],chrome,28)
        else:
            for i in range(5):
                t=i*step/5
                p=self.v(.052,t,.124)
                self.b.ellipsoid(p,[.013,.013,.0056],trim,8)
                self.b.pipe([p,p+[0.,0.,self.s*.012]],[.0095,.009],silver,6)
                self.b.ellipsoid(p+[0.,0.,self.s*.012],[.008,.008,.0018],chrome,6)
        p=self.v(.251,.3,.121)
        self.b.pipe([p,p+[0,0,.032*self.s]],.0038,rubber,7)
        self.b.ellipsoid(p+[0,0,.032*self.s],[.004,.004,.005],silver,7)
    def blade(self,t,path,face,depth=.019):
        # A slightly chamfered, concave forged spoke. Radius, sweep, half width and depth.
        profile=[(-.84,-1),(-1,-.78),(-1,-.17),(-.85,0),(.85,0),(1,-.17),(1,-.78),(.84,-1),(-.84,-1)]
        p=[]
        for r,da,w,z in path:
            p.append([self.v(r,t+da+u*w/r,z+v*depth)for u,v in profile])
        self.b.sheet(p,face)
    def spokes(self,design,sport=False):
        b=self.b
        finish=color({3:mat(0xe5e6ec,.21,.239),4:mat(0x464d5b,.73,.218),5:mat(0xcba15d,.71,.24),
                      6:mat(0x88898d,.84,.189),7:mat(0xc2975d,.79,.248),8:graphite,9:chrome,10:mat(0xf3f5fe,.54,.312),11:gunmetal}.get(design,silver if sport else graphite))
        self.flange(finish,design in [4,5,8,11])
        n={3:12,4:6,5:13,6:6,7:14,8:9,9:5,10:8,11:5}.get(design,5 if sport else 7)
        if design==8:
            self.ring([(.112,.051),(.131,.09),(.145,.224),(.144,.257),(.134,.268)],carbon)
            self.ring([(.143,.087),(.145,.096),(.155,.195),(.153,.228)],finish)
            self.ring([(.151,.227),(.151,.232)],accent)
        if design==5 or design==7:
            self.ring([(.133,.231),(.133,.237),(.144,.254),(.146,.265),(.143,.265)],chrome)
            for i in range(n*2):
                b.ellipsoid(self.v(.249,(i+.5)*pi/n,.142),[.0037,.0037,.0039],chrome,6)
        for j in range(n):
            t=j*step/n
            if design==3:
                self.blade(t,[(.071,0,.013,.118),(.104,0,.024,.129),(.209,.03,.026,.146),(.269,.051,.029,.139)],finish)
            elif design==4:
                for d in [-1,1]:
                    self.blade(t,[(.069,.117*d,.018,.117),(.148,.168*d,.019,.134),(.249,.225*d,.019,.138),(.269,.197*d,.019,.133)],finish)
                    b.pipe([self.v(r,t+d*off,z)for r,off,z in [(.113,.149,.129),(.148,.168,.135),(.223,.212,.139),(.252,.22,.138)]],.0027,accent,6)
            elif design in [5,7]:
                for d in [-1,1]:
                    self.blade(t,[(.061,.071*d,.007,.117),(.129,.174*d,.006,.124+d*.006),(.222,.267*d,.006,.138),(.239,.28*d,.007,.132)],finish,.009)
            elif design==6:
                self.blade(t,[(.054,0,.017,.121),(.111,-.044,.027,.13),(.221,-.134,.027,.147),(.268,-.171,.034,.138)],finish,.038)
                self.blade(t,[(.097,-.042,.003,.131),(.141,-.061,.007,.137),(.227,-.14,.006,.149)],gunmetal,.004)
            elif design==8:
                self.blade(t,[(.113,.0,.012,.15),(.185,.135,.018,.16),(.234,.327,.028,.158),(.269,.389,.037,.144)],finish)
            elif design==9:
                self.blade(t,[(.072,0,.037,.118),(.128,.027,.03,.131),(.222,.023,.037,.151),(.27,0,.064,.132)],finish,.042)
                self.blade(t,[(.08,.01,.013,.125),(.187,.022,.007,.148),(.251,.01,.002,.143)],tint_dark,.011)
            elif design==10:
                self.blade(t,[(.069,.03,.013,.119),(.136,-.014,.023,.145),(.241,-.022,.032,.141),(.27,-.01,.019,.12)],finish,.028)
            elif design==11:
                for d in [-1,1]:
                    self.blade(t,[(.072,.067*d,.01,.122),(.131,.076*d,.01,.133),(.147,.09*d,.012,.137),(.265,.33*d,.013,.146)],finish,.027)
                    self.blade(t,[(.151,.091*d,.002,.138),(.265,.324*d,.003,.148)],chrome,.005)
            else:
                for d in [-1,1]:
                    self.blade(t,[(.071,.095*d,.011,.119),(.111,.16*d,.015,.129),(.215,.188*d,.009,.138),(.266,.208*d,.015,.124)],finish,.024)
tint_dark=mat(0x222327,.67,.216,2)

def set_stock(b,axles,sport,design=0):
    for k in range(4):
        side=1 if k%2 else -1
        x=axles[k//2]
        z=side*(.885 if sport else .858)
        center=array([x,.352,z])
        b.pivots[3+k]=center;b.pivots[7+k]=center
        hub=Hub(b,center,side)
        b.group=3+k
        hub.tyre();hub.brake();hub.spokes(design,sport)
        b.group=7+k;hub.caliper()
        b.group=0
        # Wheel well and axle cover are concentric, not a box extending to road level.
        hub.ring([(-.20,.308),(-.181,.318),(-.159,.316),(-.157,.309),(-.157,.0)],rubber,48)
        a=np.linspace(-.618,pi+.618,48)
        b.sheet([[hub.v(.407,t,w) for t in a]for w in [-.204,-.043]],rubber)
        b.sheet([[hub.v(r,t,-.188) for t in a]for r in [.001,.412]],rubber)

def custom():
    b=Body()
    hub=Hub(b,np.zeros(3),1.)
    for i in range(6):
        b.group=i
        hub.tyre();hub.brake();hub.spokes(6+i)
    b.group=10;hub.caliper()
    b.write('wheels.car')
