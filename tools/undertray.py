"""Transmission tunnels, skid plates, exhaust and suspension, visible during tricks."""
from vehicles import mat, trim, dark, silver, carbon, vents, gunmetal, accent, rot
from math import atan2, hypot
import numpy as np

steel=mat(0x777e89,.74,.31,2)
kevlar=mat(0x51402c,.32,.41,7)
bronze=mat(0x8d674d,.84,.35,2)
titanium=mat(0x6a7186,.82,.25,2)
ceramic=mat(0x414349,.52,.35,7)
shield=mat(0x8c8a7c,.76,.34,2)
alloy=mat(0x434e5a,.69,.41,2)
bolt=mat(0xb6bab8,.71,.24,2)
rib=mat(0x24272b,.48,.48)
housing=mat(0x171d24,.42,.39)
insulator=mat(0x4f587b,.47,.31)

def chassis(b,name):
    b.group=0
    front=b.pivots[3,0]
    rear=b.pivots[5,0]
    # The sports coupe and endurance cars have sealed flat floors. Dirt and
    # grand-touring cars expose more of the driveline and protective tubes.
    rally=name=='kestrel'
    racing=name in ('lynx','nova','vela')
    mid=name in ('nova','vela')
    origin=.076 if name=='vela' else .124
    y=origin
    depth=.55 if name!='vela' else .43
    f=front+depth
    r=rear-depth
    b.box([(f+r)*.5,y+.031,0],[f-r,.072,1.343],carbon if racing else housing)
    if name=='vela':
        b.box([-1.665,.143,0],[.688,.108,1.41],vents)
        for sign in [-1,1]:
            b.box([-.07,.11,.743*sign],[1.95,.061,.111],carbon)
    def fastener(x,z,h,rad=.011):
        b.ellipsoid([x,h,z],[rad,rad*.58,rad],bolt,8)
    def bar(a,d,w,h,color,thick=.013):
        x,z=a;dx,dz=d[0]-x,d[1]-z
        b.box([x+dx*.5,h,z+dz*.5],[hypot(dx,dz),thick,w],color,rot(1,-atan2(dz,dx)))
    for s in (-1,1):
        for x in [front,rear]:
            # Lower cradle, left and right triangular control arms, ribbed axle boots.
            b.box([x,y-.013,.441*s],[.63,.019,.278],rib)
            b.box([x,y-.024,.409*s],[.484,.009,.168],dark)
            for face in (-1,1):
                a=(x+face*.285,s*.247)
                endpoint=(x+face*.061,.681*s)
                bar(a,endpoint,.078,y-.032,alloy)
                bar((x+face*.287,s*.245),(x+face*.196,.54*s),.022,y-.04,steel,.009)
                fastener(*a,y-.041,.019)
                fastener(*endpoint,y-.041,.016)
            b.pipe([[x,y-.018,s*.21],[x,y-.018,s*.615],[x,y+.04,s*.691],[x,.292,s*.76]],[.012,.012,.019,.026],silver,10)
            for k in range(6):
                b.box([x,y-.019,(.469+.018*k)*s],[.041,.04,.007],trim)

        # Reinforced sills and underfloor air channels.
        tip=front-.388
        end=rear+.426
        midx=(tip+end)*.5
        length=tip-end
        b.box([midx,y+.018,.759*s],[length,.062,.174],carbon)
        b.box([midx,y-.018,.81*s],[length*.972,.008,.015],titanium if racing else steel)
        b.box([midx,y-.012,.432*s],[length,.017,.382],ceramic if racing else alloy)
        b.box([midx,y-.023,.423*s],[length*.916,.01,.305],carbon if mid else rib)
        for z in [.619,.771]:
            for x in np.linspace(end+.05,tip-.05,7):fastener(x,z*s,y-.021,.012)
        if racing:
            for z in [.322,.453,.587]:
                b.box([midx,y-.034,z*s],[length*.956,.012,.016],alloy)
            for x in np.linspace(end+.133,end+.402,6):
                b.box([x,y-.04,.453*s],[.029,.009,.236],trim,rot(2,.21))
            bar((end-.11,s*.207),(midx+.08,s*.624),.032,y-.042,steel)
            bar((tip-.061,s*.279),(tip-.353,s*.585),.049,y-.041,alloy)
        else:
            for x in np.linspace(end+.16,tip-.16,4):
                bar((x-.143,s*.282),(x+.143,s*.592),.065,y-.034,steel)
                bar((x+.143,s*.282),(x-.143,s*.592),.042,y-.042,alloy)
            b.pipe([[end-.049,y-.016,.676*s],[midx,y-.016,.676*s],[tip+.056,y-.016,.676*s]],.018,bronze,10)
            for z in [.621,.731]:
                b.box([midx,y-.031,z*s],[length-.057,.014,.027],silver if rally else alloy)
        # Heat-stained pipe collars and paired headers. Mid-engine cars have
        # a short exhaust run from the rear of the transmission.
        exhaust=s*(.079 if rally or name=='nova' else .542)
        center=.143*s
        a=rear+.691 if mid else front-.213
        elbow=rear-.246
        b.pipe([[a+.14,y+.087,s*.224],[a,y-.004,center],[a-.144,y-.018,center],
                [elbow+.269,y-.018,center],[elbow+.115,y-.019,s*.248],
                [elbow+.018,y-.009,exhaust],[r,y+.057,exhaust]],
                [.015,.018,.026,.026,.027,.042,.042],bronze if not mid else titanium,16)
        for x in np.linspace(elbow+.32,a-.197,4 if mid else 8):
            b.pipe([[x-.013,y-.018,center],[x+.013,y-.018,center]],.028,insulator,10)
            b.pipe([[x+.006,y-.018,center],[x+.011,y-.018,center]],.029,steel,10)
        b.ellipsoid([(a+elbow)*.5,y-.023,center],[.187,.031,.042],shield,14)
        for x in np.linspace(elbow+.139,elbow+.308,5):
            b.box([x,y-.022,.06*s],[.014,.033,.081],titanium)
        for x in [front,rear]:
            b.box([x,y-.016,.183*s],[.41,.038,.036],ceramic)
            for k in [-1,1]:fastener(x+k*.158,.178*s,y-.037,.014)
        # High wear areas are protected by replaceable strips.
        if mid:
            b.box([.536,y-.014,.131*s],[1.103,.014,.103],kevlar)
        b.box([f-.141,y-.021,.387*s],[.223,.016,.464],alloy if not rally else steel)
        for j in range(5):
            b.box([f-.115,y-.033,(.195+.066*j)*s],[.137,.009,.026],dark)
        for j in range(4):
            z=s*(.16+j*.146)
            bar((r-.064,z),(r+.238,z*.764),.025,y-.038,rib,.043)
        b.box([end+.411,y-.036,.783*s],[.315,.012,.034],accent)
    x=rear if mid else front
    # Skid plate on the rally car, smaller gearbox access hatches on GT cars.
    if rally:
        b.box([front-.03,y-.058,0],[.791,.016,.604],steel)
        for j in range(4):
            for k in range(4):
                b.box([front+.23-.108*k,y-.068,-.184+.119*j],[.06,.008,.092],vents)
        for x in (front-.318,front+.302):
            for z in (-.246,.246):fastener(x,z,y-.074,.017)
    else:
        b.box([x,y-.023,0],[.55,.033,.216],trim)
        b.box([x,y-.047,0],[.431,.016,.166],housing)
        for d in np.linspace(-.187,.187,9):
            b.box([x+d,y-.057,0],[.017,.008,.177],steel)
    b.box([-.03,y-.024,0],[1.713,.036,.131],kevlar if racing else alloy)
    for x in np.linspace(-.711,.663,6):
        b.box([x,y-.047,0],[.03,.014,.331],trim)
        for z in [-.094,.094]:fastener(x,z,y-.054,.012)

