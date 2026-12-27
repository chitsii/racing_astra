"""Wayfinding and animated display source plates for the Meridian transit lines."""
from graphics import SRC,OUT,ROOT,Image,ImageFont,ImageDraw,text,font,texture
import math
ink='#091527'
white='#f2f8ff'
colors=['#04eace','#fab230','#ff4d24','#428bff','#acfb16','#de206a']
def jp(d,label,xy,size,c):
    f=ImageFont.truetype(SRC/'NotoSansJP.ttf',size)
    f.set_variation_by_axes([810])
    d.text(xy,label,anchor='mm',font=f,fill=c)
def station(i):
    accent=colors[i]
    en,local=[('HALO CENTRAL','光輪中央駅'),('SKY TERMINAL','天空ターミナル'),('CROWN SPIRE','クラウンタワー'),
        ('ZENITH','天頂駅'),('WEST ARC','西環状駅'),('MERIDIAN','メリディアン')][i]
    im=Image.new('RGB',(1024,256),ink)
    d=ImageDraw.Draw(im)
    d.rectangle((0,0,1024,17),accent)
    d.rectangle((0,238,1024,256),accent)
    d.rounded_rectangle((66,46,239,215),98,outline=accent,width=17)
    text(d,'M'+str(i+1),153,129,83,white)
    jp(d,local,(552,96),min(80,527//len(local)),white)
    text(d,en,583,179,52,accent,1)
    d.polygon([(884,76),(947,127),(884,178),(884,145),(838,145),(838,109),(884,109)],white)
    return im
def line(i):
    accent=colors[i]
    im=Image.new('RGB',(1024,256),accent)
    d=ImageDraw.Draw(im)
    for j in range(5):
        d.polygon([(32,198-j*37),(95,198-j*37),(218+j*6,67-j*9),(194+j*6,67-j*9)],ink)
    text(d,'METRO',456,128,174,ink)
    d.line((683,43,683,210),ink,8)
    jp(d,'天 都 線' if i==0 else '飛 翔 線',(838,96),58,ink)
    text(d,['M1   RAPID','M2   AERO'][i],836,174,50,ink,1)
    return im
def emblem(i):
    accent=colors[(i+4)%6]
    im=Image.new('RGB',(1024,256),ink)
    d=ImageDraw.Draw(im)
    if i<=2:
        for j in range(8):
            z=132+j*18
            d.arc((z-101,29,z+101,231),245-j*9,109-j*9,accent,7)
        text(d,['WALL RIDE','INVERT','FLUX DRIVE'][i],646,128,152,white)
    elif i==3:
        im=Image.new('RGB',(1024,256),'#f5f4e0')
        d=ImageDraw.Draw(im)
        text(d,'AETHER',584,125,203,'#1823e1')
        for j in range(4):
            d.polygon([(59+j*36,52),(81+j*36,52),(143+j*31,205),(110+j*31,205)],'#1823e1')
        d.rectangle((913,0,1024,256),'#1823e1')
    elif i==4:
        for j in range(5):
            x=j*24
            d.polygon([(26+x,50),(39+x,50),(115+x,128),(39+x,207),(26+x,207),(93+x,128)],accent)
        text(d,'HYPERION',623,121,155,'#f0f5f7',1)
    elif i==5:
        for j in range(22):
            d.line([(j*64,255),(155+j*64,0)],'#243956',5)
        text(d,'CYGNUS',514,128,203,'#8bf7fd',1)
    elif i==6:
        d.rectangle((0,0,1024,256),'#092423')
        for j in range(120):
            c=i*.1+j*math.pi/45.
            x=518+j*1.8
            y= math.cos(c)*81+128
            d.ellipse((x-6,y-6,x+6,y+6),fill=accent)
        text(d,'L U M E',250,122,136,white)
        text(d,'LAB',887,122,116,accent)
    else:
        im=Image.new('RGB',(1024,256),'#ff4c0e')
        d=ImageDraw.Draw(im)
        jp(d,'極光電機',(414,125),174,ink)
        for j in range(3):
            z=770+j*61
            d.polygon([(z,216),(z+39,216),(z+116,39),(z+78,39)],ink)
    return im
def build():
    pages=[station(i) for i in range(6)]+[line(i) for i in range(2)]+[emblem(i) for i in range(8)]
    with (OUT/'transit.bin').open('wb') as fp:
        for i in range(4):
            tile=Image.new('RGB',(1024,1024))
            for j in range(4):tile.paste(pages[i*4+j],(0,j*256))
            texture(fp,tile)
    preview=Image.new('RGB',(768,768))
    for i,p in enumerate(pages):preview.paste(p.resize((384,96)),(384*(i%2),96*(i//2)))
    preview.save(ROOT/'shots'/'transit.jpg',quality=94)
if __name__=='__main__':build()
