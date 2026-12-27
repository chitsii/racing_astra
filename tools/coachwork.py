"""Spline coachwork, glasshouse and mechanical detail for the second car set."""
from vehicles import *
from dataclasses import dataclass


amber=mat(0xff8108,.11,.25,16,1)
reflector=mat(0xee4131,.21,.36,16,1)
ink=mat(0x10131c,.36,.36)
opal=mat(0xe0ebfc,.28,.28,16,1)
brass=mat(0xc89852,.83,.22,2)
mesh=mat(0x24262a,.411,.28,27)
enamel=mat(0x192431,.42,.2)
satin=mat(0x52585d,.42,.21)

def rounded_ring(center,x,y,hw,hh,rad,n=7):
    x=array(x);y=array(y)
    pts=[]
    for k in range(4):
        dx=1 if k in (0,3) else -1
        dy=1 if k<2 else -1
        for a in np.linspace(k*pi*.5,(k+1)*pi*.5,n):
            pts.append(center+x*((hw-rad)*dx+rad*cos(a))+y*((hh-rad)*dy+rad*sin(a)))
    return array(pts+pts[:1])

def plaque(b,p,u,v,hw,hh,r,face,edge=None,thick=.006):
    pts=rounded_ring(p,u,v,hw,hh,r)
    n=norm(np.cross(u,v))
    b.add(np.vstack((pts,p)),n,[[len(pts),i,i+1] for i in range(len(pts)-1)],face)
    if edge:b.pipe(pts,thick,edge,7)
    return pts

def tube(b,start,end,r,m,n=16):
    start,end=array(start),array(end)
    axis=norm(end-start)
    perp=np.eye(3)[np.argmin(abs(axis))]
    x=norm(np.cross(axis,perp));y=np.cross(axis,x)
    def disc(o,r):
        return [o+(cos(a)*x+sin(a)*y)*r for a in np.linspace(0,pi*2,n+1)]
    b.sheet([disc(start,.00001),disc(start,r),disc(end,r),disc(end,.00001)],m)

def mirror(b,x,y,z,arm,scale=1.,vintage=False):
    s=np.sign(z)
    p=array([x,y,z])
    b.pipe([array(arm),p+[.042,-.036,-s*.082],p],[.021,.019,.024],chrome if vintage else carbon)
    w,h=(.076,.074) if vintage else (.12,.054)
    finish=chrome if vintage else paint
    b.ellipsoid(p+[.012,0,0],array([.094,h*1.13,w*1.19])*scale,finish,36)
    q=np.linspace(0,2*pi,41)
    pts=[p+array([-.101+.019*s*cos(a),h*sin(a),w*cos(a)])*scale for a in q]
    b.sheet([pts,array(pts)+[.063,0,0]],trim)
    b.pipe(pts,.006,trim)
    b.add(pts+[p+[-.101*scale,0,0]],[-1,0,.17*s],
          [[len(pts),i,i+1]for i in range(len(pts)-1)],
          mat(0xb0bdc8,.92,.05,37,int(s>0)),
          [[.5+.5*cos(a),.5-.5*sin(a)]for a in q]+[[.5,.5]])

@dataclass
class Cabin:
    # profile stations from the windshield base across the roof to the rear glass
    cowl:float; deck:float; bow:float; roof:float
    rear:float; tailgate:float; boot:float
    width:float; top:float; floor:float; windshield_width:float
    target:int
    def surface(self,t,q):
        # q is signed from -1 to +1, positive towards the passenger side.
        x0=self.cowl; x1=self.bow; x2=self.rear; x3=self.tailgate
        k=min(2,int(t));u=t-k
        shifts=[-.126,-.047,.061,.095]
        low=[self.width,self.top,self.top*1.014,self.windshield_width]
        z=q*(low[k]*(1.-u)+low[k+1]*u)
        x=[x0,x1,x2,x3]
        h=[self.deck,self.roof,self.roof-.003,self.boot]
        px=x[k]*(1.-u)+x[k+1]*u+(shifts[k]*(1.-u)+shifts[k+1]*u)*z*z
        py=h[k]*(1.-u)+h[k+1]*u+4.*u*(1.-u)*[.026,.034,.042][k]-.093*z*z
        return array([px,py,z])
    def build(self,b):
        base=self.surface
        coat=carbon if self.target==4 else paint
        # Front and rear glass and the roof use co-located analytic edges.
        for k in range(3):
            for l,h in [(-1.,-.942),(-.942,.942),(.942,1.)]:
                t=np.linspace(k,k+1,18)
                mid=l<0 and h>0
                z=np.linspace(l,h,41 if mid else 5)
                panel=array([[base(i,j)for j in z] for i in t])
                if k!=1 and mid:b.sheet(panel,glass)
                else:
                    b.sheet(panel,coat)
                    b.sheet(panel-[.0,.018,0],alcantara,True)
                if k!=1 and not mid:
                    b.pipe([base(i,l if l>0 else h)for i in t],.014,trim)
            for v in [0,1]:
                b.pipe([base(k+v,j) for j in np.linspace(-1.,1.,37)],.0125,trim,8)
        for s in [-1,1]:
            # Pillars, seals and quarterlights. The inner liner blocks the sky
            # beyond the windshield edge even from an off-axis cockpit camera.
            a=base(0,s);d=base(3,s)
            def bottom(t):
                r=t/3.;p=base(t,s)
                return array([p[0],self.floor+.018*(r-.5)**2,s*(self.width+(self.windshield_width-self.width)*r+.018*sin(pi*r))])
            def side(t,v):
                return (1-v)*bottom(t)+v*base(t,s)+array([0.,0.,s*sin(v*pi)*.015])
            col=silver if self.target==5 else carbon
            pillar=1.48 if self.target!=5 else 1.87
            for u0,u1,material in [(0.,.047,coat),(.047,pillar-.033,glass),(pillar-.033,pillar+.044,col),
                                    (pillar+.044,2.279,glass),(2.279,3.,coat)]:
                tt=np.linspace(u0,u1,19)
                b.sheet([[side(t,v)for t in tt]for v in np.linspace(0.,1.,12)],material,s<0)
                if material!=glass:
                    b.sheet([[side(t,v)-[0.,0.,s*.023]for t in tt]for v in np.linspace(0.,1.,5)],upholstery,s>0)
            for u in [pillar,2.289]:
                b.pipe([side(u,v) for v in np.linspace(0.,1.,9)],.019,col)
            b.pipe([bottom(u)for u in np.linspace(0,3,47)],.015,col)
            b.pipe([base(u,s)for u in np.linspace(0,3,55)],.019,col,8)
            b.pipe([base(u,s)-[.029,.012,.027*s] for u in np.linspace(0.,1.15,29)],.034,alcantara)
            b.pipe([base(u,s)-[.032,.018,.051*s]for u in np.linspace(.025,1.,19)],.008,upholstery,6)
            b.pipe([base(u,s)-[0.,.032,.013*s]for u in np.linspace(1.,2.,15)],.022,alcantara)
            b.pipe([base(1,j*s)-[.013,.018,.0]for j in np.linspace(0.,1.,23)],.022,trim)
            # Body-coloured haunch from the glass sill to the shoulder.
            samples=np.linspace(0,3.,60)
            shoulder=[bottom(u)for u in samples]
            b.sheet([shoulder,array(shoulder)+[0,-.13,.049*s],array(shoulder)+[0,-.245,.054*s]],coat,s<0)
            if self.target!=4:
                b.pipe([[p[0],p[1]-.054,p[2]-.031*s]for p in shoulder],.049,alcantara)
        if self.target!=4:
            # Helmet restraint hoop and braced cage behind the front seats.
            x=self.rear+.064
            b.pipe([[x,.205,-.735],[x,self.roof-.162,-.607],[x,self.roof-.093,-.541],[x,self.roof-.093,.541],
                    [x,self.roof-.162,.607],[x,.205,.735]],.028,graphite)
            for side in [-1,1]:
                b.pipe([[x,self.roof-.137,.584*side],[x,.33,-side*.645]],.023,accent)
                b.pipe([[x,self.roof-.146,.61*side],[self.tailgate,.522,.54*side]],.022,trim)
            b.box([self.tailgate+.019,.655,0],[.12,.393,self.windshield_width*2.],alcantara)

class Shell:
    """Cross sections interpolate across the wheel openings without flat caps."""
    def __init__(self,body,cabin,fore,aft,axles,tables,arch_radius=.398,extra=0.):
        self.b=body;self.cabin=cabin
        self.fore=fore;self.aft=aft;self.axles=axles
        self.arch=arch_radius
        self.extra=extra
        x,w,h,hood=array(tables).T
        self.width=Curve(x,w)
        self.height=Curve(x,h)
        self.hood=Curve(x,hood)
        self.taper=.149 if cabin.target==4 else .101
    def ax(self,x,w):
        xn=np.where(x>0,x/self.fore,x/self.aft)
        return x-self.taper*np.abs(w)**3.42*xn**9
    def y(self,x,w):
        h=self.hood(x)
        a=np.abs(w)
        u=np.clip(a/.958,0,1)
        crown=self.height(x)-h
        ridge=np.exp(-((a-.798)/.095)**2)*.013
        if self.cabin.target==4:
            # Separate wheel pods rise from the central spine.
            u=np.clip((u-.47)/.53,0.,1.)
            u=u*u*(3.-2.*u)
        else:
            u=u*u*(1.69-.69*u)
        return h+crown*u+ridge-.006*a*a
    def nose(self,side,z,y,delta=0.):
        x=self.fore if side>0 else -self.aft
        f=np.abs(z/self.width(x))
        xx=self.ax(x,f)+side*delta
        return array([xx,y,z])
    def skins(self):
        b=self.b;t=self.cabin;target=t.target
        axles=self.axles
        a=self.arch
        x=np.unique(np.concatenate([np.linspace(-self.aft,self.fore,203)]+[k+np.cos(np.linspace(-.18*pi,pi*1.18,76))*a for k in axles]))
        x=x[np.diff(x,prepend=-9.)>.00021]
        f=np.minimum(abs(x-axles[0]),abs(x-axles[1]))
        height=self.height(x)
        radius=self.width(x)
        y0=.139+.026*(abs(x)/self.fore)**5
        base=np.where(f<a,.352+np.sqrt(np.maximum(0,a*a-f*f)),np.maximum(y0,.352-15.*(f-a)))
        for s in [-1,1]:
            cross=[]
            for lift,offset in [(0.,-.037),(.034,-.017),(.073,-.013),(.146,-.015),(.42,-.029),(.61,-.019),(.76,-.012),(.873,.0025),(.915,.002),(.97,-.011),(1.,-.028)]:
                inset=np.clip((f-a)*4.,0.,1.)
                dz=offset*(.4+.6*inset)
                if target==4:dz-=.125*inset*np.sin(lift*pi)**2
                y=base+(self.y(x,.97)-base)*lift
                cross.append(np.stack((self.ax(x,1.),y,(radius+dz)*s),axis=1))
            for w in np.linspace(.957,0.,36):
                cross.append(np.stack((self.ax(x,w),self.y(x,w),radius*w*s),axis=1))
            b.sheet(cross,paint,s>0)
            verts,tri=b.mesh[0].pop()
            center=verts['p'][tri].mean(axis=1)
            cx,cy,cz=center.T
            z=abs(cz)
            # Open the entire glasshouse. The sill and the cowl overlap this edge.
            zmax=t.width+(t.windshield_width-t.width)*np.clip((t.cowl-cx)/(t.cowl-t.tailgate),0.,1.)
            mask=(z<zmax-.017)&(cx>t.tailgate+.095*z*z-.029)&(cx<t.cowl-.126*z*z+.018)
            b.mesh[0].append((verts,tri[~mask]))
            skirt=carbon if target!=5 else chrome
            b.box([-.11,.483,(.706 if target==4 else .82)*s],[1.92,.488,.048],rubber)
            for k in axles:
                phi=np.linspace(0,pi,52)
                xx=k+a*np.cos(phi)
                y=.352+a*np.sin(phi)
                rim=np.stack((xx,y,(self.width(xx)-.003)*s),axis=1)
                b.pipe(rim,.015,ink,8)
                b.sheet([rim,rim-[0,0,.317*s]],rubber)
                # Rolled wheel lip, plus real bolt heads on the rally arches.
                b.pipe(rim+[0,.015,.003*s],.014,paint)
                if target==3:
                    lip1=rim+[0.,0.,.019*s]
                    lip2=lip1+np.stack((.051*np.cos(phi),.045*np.sin(phi),np.full(len(phi),-.008*s)),axis=1)
                    b.sheet([rim,lip1,lip2,lip2-[0,0,.036*s]],carbon)
                    for p in ((lip1+lip2)*.5)[2::6]:b.ellipsoid(p+[0.,0.,s*.004],[.006,.006,.006],silver,8)
                    b.box([k-.441,.216,.936*s],[.022,.249,.196],rubber,rot(2,.123))
                    b.box([k-.466,.151,.938*s],[.015,.037,.168],accent,rot(2,.123))
            low=axles[1]+.39;high=axles[0]-.39
            path=[[u,.16,s*(self.width(u)+.025)]for u in np.linspace(low,high,28)]
            b.pipe(path,.036,skirt)
            b.pipe(array(path)+[.0,-.018,s*.024],.008,accent)
            center=(high+low)*.5
            b.box([center,.168,s*.924],[high-low,.085,.141],skirt)
            if target!=4:
                # Shut lines and inset handles on the doors.
                u=.635 if target==3 else .547
                v=-.651 if target==3 else -.79
                path=[[u,t.floor-.085],[u+.074,.68],[high-.05,.35],[high-.124,.253],
                      [v+.062,.236],[v-.091,.328],[v-.079,.552],[v-.048,t.floor-.087]]
                b.pipe([[xx,yy,s*(self.width(xx)-.009)] for xx,yy in path],.004,trim,6)
                b.box([v+.175,t.floor-.13,s*(self.width(v+.175)-.005)],[.148,.027,.027],chrome if target==5 else carbon)
                b.pipe([[v-.022,t.floor-.108,.955*s],[0.,t.floor-.128,.944*s],[u+.08,t.floor-.135,.959*s]],.004,trim,6)
        # Tuck an undertray below the occupants; do not cross the wheel openings.
        b.box([(self.fore-self.aft)*.5,.191,0],[self.fore+self.aft-.212,.103,1.44],carbon)
        for side in [-1,1]:
            xx=self.fore if side>0 else -self.aft
            w=np.linspace(-1.,1.,91)
            limit=self.y(xx,w)
            panel=[]
            for u in [0.,.064,.834,.98,1.]:
                z=w*self.width(xx)
                y=.149+(limit-.149)*u
                panel.append(np.stack((self.ax(xx,w),y,z),axis=1))
            b.sheet(panel,paint,side<0)
        t.build(b)
    def strip(self,side,lo,hi,profile,mt,steps=51):
        pts=[[self.nose(side,z,y,delta)for z in np.linspace(lo,hi,steps)]for y,delta in profile]
        self.b.sheet(pts,mt,side<0)
    def band(self,side,z0,z1,y,ofs,r,mt):
        self.b.pipe([self.nose(side,z,y,ofs)for z in np.linspace(z0,z1,42)],r,mt,9)
    def recess(self,side,center,w,h,rad,mt,trim=trim,depth=.026):
        b=self.b
        outline=rounded_ring([0.,*center],[0,0,1],[0,1,0],w,h,rad)
        p=[self.nose(side,z,y,depth)for _,y,z in outline]
        pivot=self.nose(side,center[1],center[0],depth)
        # Several concentric contours follow the curvature across wide openings.
        sections=[]
        for v in np.linspace(.001,1.,9):
            sections.append([self.nose(side,pivot[2]+(z-pivot[2])*v,pivot[1]+(y-pivot[1])*v,depth)for _,y,z in outline])
        b.sheet(sections,mt,side>0)
        b.pipe(p,.012,trim,7)
        b.sheet([p,[self.nose(side,z,y,.0)for _,y,z in outline]],ink)
    def diffuser(self,x,y,radius):
        b=self.b;span=radius
        self.strip(-1,-span,span,[(.128,.073),(.141,.089),(y,.056),(y+.052,.038)],carbon)
        self.band(-1,-span,span,.135,.096,.008,trim)
        for z in np.linspace(-span*.9,span*.9,9):
            b.box([x+.063,.139,z],[.317,.197,.013],carbon,rot(2,.21))
            b.pipe([[x-.095,.086,z],[x-.06,.194,z],[x+.106,y*.77,z]],.006,graphite,5)

def rally():
    b=Body()
    # Short tail, tall windscreen, forged arches and a compact, upright hatch.
    c=Cabin(1.125,.958,.305,1.523,-1.261,-1.925,1.014,.816,.637,.921,.806,3)
    s=Shell(b,c,2.021,2.048,[1.263,-1.269],[
        (-2.048,.857,.862,.937),(-1.945,.943,.962,1.021),(-1.719,.994,1.,1.012),
        (-1.29,1.016,.981,.953),(-.91,.986,.964,.942),(-.74,.958,.918,.911),
        (0.,.942,.9,.891),(.61,.963,.93,.924),(.923,.987,.961,.941),
        (1.26,1.019,.967,.939),(1.59,1.004,.923,.884),
        (1.916,.928,.791,.756),(2.021,.839,.756,.716)],.411)
    s.skins()
    wheel_x=s.axles
    for k in [-1,1]:
        mirror(b,.449,1.022,k*1.042,[.49,.922,k*.886],.931)
        # Big vertically segmented tail lamps with a turn signal slit.
        z=.682*k
        s.recess(-1,[.746,z],.142,.142,.049,red,ink,.029)
        def ring(offset,rad,m):
            pp=rounded_ring([0.,.747,z],[0,0,1],[0,1,0],rad,rad,.038)
            b.pipe([s.nose(-1,v,y,offset) for _,y,v in pp],.0145,m)
        ring(.046,.111,tail);ring(.044,.071,tail)
        s.band(-1,z-.069,z+.069,.747,.05,.011,opal)
        s.recess(-1,[.349,.68*k],.178,.094,.024,mesh,carbon)
        s.band(-1,k*.58,k*.788,.407,.044,.013,reflector)
        # High-set LED strips, hood pins, functional louvers and fender ducts.
        s.recess(1,[.616,.593*k],.226,.098,.046,ink,trim,.031)
        s.band(1,k*.398,k*.792,.679,.05,.014,drl)
        b.pipe([s.nose(1,k*v,h,.047)for v,h in [(.789,.65),(.793,.606),(.775,.575),(.713,.559)]],.013,drl)
        for z0 in [.468,.605]:
            p=s.nose(1,z0*k,.609,.041)
            b.ellipsoid(p,[.025,.045,.063],chrome,20)
            b.ellipsoid(p+[.018,0,0],[.02,.034,.043],beam,16)
        s.recess(1,[.354,.692*k],.137,.125,.029,mesh,carbon)
        for l in [.295,.349,.403]:
            b.pipe([s.nose(1,k*z,l,.044) for z in [.569,.689,.812]],.015,carbon,7)
        for u in np.linspace(1.416,1.777,7):
            w=.441
            y=s.y(u,w)+.016
            b.box([u,y,k*w*s.width(u)],[.036,.016,.183],carbon,rot(2,-.32))
        for z in [.273,.741]:
            p=array([1.866,s.y(1.866,z)+.015,k*z*s.width(1.866)])
            b.ellipsoid(p,[.022,.012,.022],silver,12)
        b.pipe([[-1.751,1.041,k*.642],[-1.817,1.279,k*.651],[-1.737,1.512,k*.698]],.036,carbon)
        # Roof spoiler strakes and endplates.
        panel=[[-1.77,1.544],[-1.261,1.507],[-1.278,1.411],[-1.667,1.406],[-1.831,1.463]]
        b.sheet([[[x,y,k*z] for x,y in panel+panel[:1]]for z in [.627,.693]],carbon)
        for z in [.625,.694]:
            edge=[[x,y,k*z]for x,y in panel]
            b.quad(edge[:4],carbon)
            b.pipe(edge+edge[:1],.009,trim)
        b.pipe([[-1.326,1.502,k*.695],[-1.749,1.537,k*.695]],.008,accent)
        # Reflective towing straps.
        b.box([-2.103,.314,k*.354],[.075,.053,.028],red)
    s.diffuser(-2.048,.281,.833)
    s.strip(-1,-.84,.84,[(.512,.006),(.553,.049),(.586,.037),(.614,.004)],paint)
    s.strip(-1,-.563,.563,[(.61,.013),(.858,.015)],ink)
    s.recess(-1,[.436,0.],.303,.116,.018,ink,trim,.054)
    license_plate(b,-2.122,.435)
    for z in [-.091,.091]:exhaust(b,-2.161,.219,z,.071)
    b.box([-2.079,.792,0],[.037,.045,.214],chrome)
    b.box([-2.091,.801,0],[.014,.022,.164],ink,rot(0,.071))
    b.box([-2.081,.641,0],[.029,.041,.122],trim)
    b.box([-1.588,1.491,0],[.455,.046,1.373],carbon,rot(2,-.073))
    b.box([-1.54,1.406,0],[.263,.036,1.208],carbon,rot(2,-.197))
    b.box([-1.691,1.446,0],[.023,.021,.67],tail)
    b.pipe([[-1.226,1.548,0],[-1.348,1.86,0]],[.013,.003],rubber)
    b.box([-.21,1.57,0],[.42,.083,.571],paint)
    b.box([-.002,1.578,0],[.028,.064,.482],carbon)
    s.recess(1,[.452,0.],.491,.204,.037,vents,carbon,.048)
    s.strip(1,-.872,.872,[(.109,.081),(.134,.118),(.183,.075),(.204,.011)],carbon)
    s.band(1,-.862,.862,.134,.123,.008,accent)
    # A pod of four circular projector lamps on a carbon bracket.
    b.box([2.102,.647,0],[.174,.148,1.029],carbon)
    for j in range(4):
        z=(j-1.5)*.257
        p=array([2.201,.713,z])
        tube(b,p-[.128,0,0],p,.119,ink,27)
        b.pipe([p+[0,.105*cos(a),.105*sin(a)] for a in np.linspace(0,2*pi,37)],.012,chrome)
        b.ellipsoid(p,[.022,.099,.099],gunmetal,36)
        b.pipe([p+[.022,.068*sin(a),.068*cos(a)] for a in np.linspace(0,2*pi,40)],.009,drl,7)
        b.ellipsoid(p+[.028,0,0],[.016,.031,.029],beam,18)
    dash(b,.021,False);wheels(b,wheel_x,False,3)
    driver(b,-.134,-.413,1.162)
    b.box([.858,.818,0],[.409,.139,1.57],alcantara)
    b.box([-.819,.389,0],[.527,.285,1.525],alcantara)
    b.write('kestrel.car')

def grand_tourer():
    b=Body()
    c=Cabin(.786,.928,-.035,1.38,-.917,-1.872,.872,.79,.629,.891,.779,5)
    s=Shell(b,c,2.385,2.283,[1.435,-1.398],[
        (-2.283,.813,.767,.749),(-2.176,.901,.835,.846),(-1.905,.993,.875,.884),
        (-1.513,1.016,.916,.888),(-1.16,.992,.91,.909),(-.78,.931,.894,.919),
        (0.,.912,.882,.872),(.78,.94,.917,.928),
        (1.176,.992,.932,.917),(1.445,1.016,.94,.903),(1.871,.988,.845,.786),
        (2.201,.911,.772,.643),(2.385,.794,.652,.562)])
    s.skins()
    # The long hood tapers between raised fenders, with a twin louver bank.
    for side in [-1,1]:
        mirror(b,.451,.986,side*1.029,[.433,.907,side*.841],.962,True)
        for q in range(2):
            center=.397+q*.115
            for x in np.linspace(.954,1.466,9):
                p=[x,s.y(x,center)+.008,s.width(x)*side*center]
                b.box(p,[.036,.011,.098],trim,rot(2,-.12))
        path=lambda u:[[x,s.y(x,u)+.002,s.width(x)*side*u] for x in np.linspace(.81,2.304,34)]
        b.pipe(path(.341),.003,trim,5)
        b.pipe(path(.563),.004,trim,6)
        b.pipe(path(.765),.006,chrome)
        # Circular recessed lamps with a polished bezel and period grille.
        lamp=s.nose(1,side*.644,.557,.058)
        tube(b,lamp-[.114,0.,0.],lamp,.151,ink,36)
        for rad,thick,rim in [(.148,.012,chrome),(.122,.008,silver),(.105,.009,drl)]:
            b.pipe([lamp+[.009,rad*cos(a),rad*sin(a)] for a in np.linspace(0,2*pi,49)],thick,rim,10)
        b.ellipsoid(lamp,[.035,.11,.11],opal,36)
        b.ellipsoid(lamp+[.025,0.,0.],[.021,.071,.071],beam,26)
        s.recess(1,[.329,side*.687],.103,.037,.024,amber,chrome,.069)
        s.recess(-1,[.597,.621*side],.169,.079,.049,red,chrome,.03)
        for y in [.566,.606,.644]:s.band(-1,.483*side,.761*side,y,.047,.011,tail)
        s.band(-1,.482*side,.765*side,.415,.054,.011,reflector)
        for z in [.602,.743]:exhaust(b,-2.339,.211,side*z,.061)
        b.pipe([[x,.444,side*(s.width(x)-.021)]for x in np.linspace(-.981,.976,45)],.009,chrome)
        b.pipe([[x,.253,side*(s.width(x)-.011)]for x in np.linspace(-.964,.963,39)],.015,chrome)
        b.pipe([c.surface(t,side)for t in np.linspace(0.,3.,51)],.013,chrome)
        # Three chrome vents behind each front wheel.
        for x in [.758,.842,.93]:
            z=side*s.width(x)
            b.box([x,.652,z],[.051,.156,.012],mesh,rot(2,-.36))
            b.box([x+.02,.655,z+.008*side],[.01,.161,.016],chrome,rot(2,-.36))
        # Slender bumper over-riders.
        for end in [-1,1]:
            p=s.nose(end,.448*side,.36,.096)
            b.box(p,[.054,.144,.048],trim,rot(2,.06*end))
    # The centre power bulge blends into the upper skin.
    profile=[]
    for x in np.linspace(.838,2.327,78):
        high=sin((x-.838)*pi/1.489)
        profile.append([[x,s.y(x,z)+.067*(1.-(z/.206)**2)*high,z*s.width(x)] for z in np.linspace(-.206,.206,22)])
    b.sheet(profile,paint,True)
    s.recess(1,[.357,0.],.499,.167,.128,mesh,chrome,.047)
    for z in np.linspace(-.416,.416,20):
        h=.144-.31*max(abs(z)-.37,0.)
        b.pipe([s.nose(1,z,y,.06)for y in [.357-h,.357+h]],.005,silver,5)
    s.band(1,-.49,.49,.377,.081,.01,chrome)
    s.band(-1,-.795,.795,.36,.071,.035,chrome)
    s.strip(1,-.812,.812,[(.139,.025),(.208,.076),(.241,.053)],ink)
    s.band(1,-.819,.819,.247,.086,.019,chrome)
    s.strip(-1,-.839,.839,[(.155,.043),(.294,.028)],ink)
    s.band(-1,-.792,.792,.757,.026,.021,chrome)
    s.recess(-1,[.537,0.],.306,.134,.037,trim,chrome,.021)
    license_plate(b,-2.321,.536)
    for k in range(3):
        b.box([-2.299,.678,.083*(k-1)],[.024,.045,.031],brass,rot(0,-.31))
    dash(b,-.184,True)
    # Walnut accent across the dash and a leather rim.
    b.box([.221,.818,.262],[.029,.031,.881],mat(0x834b27,.064,.271))
    b.group=2
    p=b.pivots[2]
    b.pipe([p+[-.023*sin(a),np.clip(.15*sin(a),-.122,.136),.156*cos(a)] for a in np.linspace(0,2*pi,77)],.0189,mat(0x6a381b,.07,.252))
    b.group=0
    wheels(b,s.axles,False,5)
    driver(b,-.35,-.418,1.05)
    b.box([.623,.779,0],[.366,.119,1.505],alcantara)
    b.write('arden.car')

def prototype():
    b=Body()
    c=Cabin(1.292,.766,.078,1.217,-.612,-1.466,.788,.548,.441,.773,.536,4)
    s=Shell(b,c,2.461,2.415,[1.473,-1.483],[
        (-2.415,.966,.607,.646),(-2.201,1.028,.755,.719),(-1.883,1.047,.841,.769),
        (-1.477,1.064,.898,.824),(-1.116,1.05,.835,.795),(-.878,.978,.729,.713),
        (-.44,.952,.689,.733),(.01,.948,.689,.738),(.626,.966,.711,.728),
        (.878,1.032,.757,.727),(1.219,1.051,.828,.762),(1.474,1.055,.863,.728),
        (1.783,1.042,.813,.631),(2.14,1.026,.649,.503),(2.461,.947,.457,.357)],.404)
    s.skins()
    # Canopy and ram air intake feeding a dorsal spine.
    b.ellipsoid([-.734,1.177,0],[.472,.116,.191],carbon,43)
    b.ellipsoid([-.368,1.231,0],[.113,.071,.214],paint)
    plaque(b,[-.267,1.231,0],[0,0,1],[0,1,0],.143,.048,.041,ink,gunmetal)
    profile=[[-.621,1.267],[-1.65,1.16],[-2.19,1.127],[-2.117,.723],[-1.479,.748],[-.623,1.117]]
    for k in [-1,1]:
        path=[[x,y,.019*k] for x,y in profile]
        b.add(path,[0.,0.,k],[[0,1,4],[0,4,5],[1,2,3],[1,3,4]],carbon)
        b.pipe(path+path[:1],.012,trim,7)
        b.pipe([[-.821,1.187,k*.031],[-1.679,1.101,k*.03],[-2.074,1.066,k*.029]],.012,accent)
        mirror(b,.752,.937,1.011*k,[.471,.719,.574*k],.927)
        # Side pod undercut, black intakes and sculpted vanes outboard of the cockpit.
        def flank(x,y,z):return array([x,y,k*z])
        b.quad([flank(-1.017,.732,.992),flank(-.43,.632,.936),flank(-.644,.243,.996),flank(-1.031,.261,1.02)],vents)
        for j in range(4):
            h=.344+j*.091
            b.pipe([flank(-1.018,h,1.017),flank(-.581+.043*j,h,.957)],.016,carbon)
        b.pipe([flank(-1.064,.716,1.017),flank(-.259,.62,.936),flank(.677,.716,.951)],.031,paint)
        b.pipe([flank(-.672,.661,.969),flank(-.329,.299,.991),flank(.83,.229,1.041)],[.037,.048,.037],carbon)
        b.box([-.057,.147,.92*k],[2.119,.108,.339],carbon)
        b.box([.028,.128,1.095*k],[1.786,.018,.019],accent)
        for wx in s.axles:
            for j in range(9):
                x=wx+.248-.058*j
                path=[[u,s.y(u,z)+.012,k*s.width(u)*z]for u,z in [(x,.699),(x-.017,.799),(x-.051,.91)]]
                path=array(path)
                b.sheet([path-[.037,.015,0],path,path+[.008,-.018,0]],carbon)
        # Forward projector banks.
        s.recess(1,[.349,k*.745],.168,.104,.039,ink,carbon,.053)
        for j in range(4):
            z=k*(.64+j*.064)
            p=s.nose(1,z,.341,.068)
            b.ellipsoid(p,[.019,.043,.024],beam,16)
            x=2.219-.02*j
            b.pipe([[x,s.y(x,(.703+j*.05))+.016,k*s.width(x)*(.703+j*.05)] for x in np.linspace(2.34,2.16,11)],.011,drl)
        s.band(1,k*.616,k*.892,.418,.068,.011,drl)
        s.recess(1,[.254,k*.388],.198,.074,.024,vents,trim,.069)
        # Winglets, rear vent tunnels and a raised L-shaped light signature.
        for j in range(2):
            z=1.006+j*.013
            b.quad([flank(1.968,.352+.14*j,z),flank(2.24,.221+.11*j,.963),
                    flank(2.21,.226+.11*j,1.086),flank(1.986,.297+.14*j,1.079)],carbon)
        s.recess(-1,[.387,k*.628],.296,.132,.046,vents,graphite,.042)
        path=[s.nose(-1,z*k,y,.064) for z,y in [(.192,.571),(.821,.587),(.93,.567),(.942,.538),(.917,.371),(.872,.34)]]
        b.pipe(path,.029,ink)
        b.pipe(array(path)-[.024,0,0],.0145,tail)
        for j in range(10):
            z=k*(.634+j*.028)
            b.pipe([s.nose(-1,z,h,.057)for h in [.487,.531]],.006,tail,6)
        exhaust(b,-2.479,.438,.181*k,.077)
        # Taper the outside diffuser fences into the rear arches.
        edge=[[-2.503,.156],[-2.418,.339],[-2.317,.37],[-1.997,.213],[-2.078,.101]]
        for dz in [-.009,.009]:
            zz=.954*k+dz
            b.add([[x,y,zz] for x,y in edge],[0,0,k],[[0,1,2],[2,3,0],[3,4,0]],carbon)
        b.pipe([[x,y,.954*k] for x,y in edge+edge[:1]],.009,carbon,6)
        b.pipe([[-2.462,.224,k*.954],[-2.384,.354,k*.954],[-2.319,.366,k*.954]],.009,accent,7)
    s.strip(1,-1.024,1.024,[(.079,.064),(.097,.087),(.153,.03),(.182,.0)],carbon)
    s.band(1,-1.016,1.016,.099,.088,.009,accent)
    s.diffuser(-2.424,.261,.986)
    s.strip(-1,-.977,.977,[(.625,.053),(.664,.078),(.688,.019)],carbon)
    s.band(-1,-.177,.177,.58,.092,.016,redline)
    b.box([-2.477,.276,0],[.031,.111,.34],trim)
    b.quad([[-2.498,.319,-.16],[-2.498,.319,.16],[-2.498,.233,.16],[-2.498,.233,-.16]],plate)
    aero(b,-2.181,1.127,1.011,.719)
    # Single bucket, quick-release wheel and compact telemetry pod.
    b.box([.507,.481,0],[.984,.15,1.157],carbon)
    b.box([.456,.682,0],[.298,.196,.681],alcantara)
    b.box([.307,.693,0],[.061,.207,.471],gunmetal)
    b.box([.279,.692,0],[.019,.196,.454],rubber)
    b.quad([[.268,.774,-.21],[.268,.774,.21],[.268,.614,.21],[.268,.614,-.21]],screen)
    b.box([.302,.803,0],[.079,.019,.482],alcantara)
    b.ellipsoid([.84,.677,0],[.488,.102,.563],alcantara,49)
    panel_rot=rot(1,-.577)
    gps=array([.183,.699,.365])
    b.box(gps,[.076,.204,.221],carbon,panel_rot)
    b.box(gps+panel_rot@[-.038,0,0],[.009,.197,.215],gunmetal,panel_rot)
    b.box(gps+panel_rot@[-.043,0,0],[.005,.187,.205],ink,panel_rot)
    b.quad([gps+panel_rot@[-.047,.086*v,.094*u] for v,u in [(1,-1),(1,1),(-1,1),(-1,-1)]],navigation)
    for k in [-1,1]:
        b.pipe([[-.43,.718,.48*k],[.16,.74,.50*k],[.509,.746,.489*k],[1.037,.749,.503*k]],.038,alcantara)
        b.pipe([[-.955,.537,.498*k],[-.571,1.141,.374*k],[.012,1.149,.416*k]],.024,graphite)
        vent(b,.274,.706,k*.361,.061,.04,.192*k)
    b.ellipsoid([-.561,.711,0],[.103,.365,.254],carbon)
    b.ellipsoid([-.576,1.,0],[.082,.129,.146],alcantara)
    pivot=array([.018,.586,0.])
    b.group=2;b.pivots[2]=pivot
    pad=rounded_ring(pivot,[0,0,1],[0,1,0],.151,.123,.055,10)
    b.pipe(pad,.019,alcantara)
    b.box(pivot,[.063,.12,.246],carbon)
    b.box(pivot+[-.042,.018,0],[.023,.059,.121],trim)
    for j in range(-5,6):
        b.ellipsoid(pivot+[-.049,.051,j*.016],[.005,.005,.005],cyan if j<2 else amber,9)
    rim(b,pivot)
    b.group=0
    wheels(b,s.axles,True,4)
    driver(b,-.387,0,.945)
    b.write('nova.car')

if __name__=='__main__':
    rally()
    prototype()
    grand_tourer()
