"""Fictional trackside signage, racing flags and application icon."""
from prepare import *
dark='#0a1019'; coral='#ff4b27'; lime='#c1fc3b';blue='#1341dd'
def font(sz,kind=0):
    return ImageFont.truetype(SRC/(['BarlowCondensed-BoldItalic','Barlow-Bold','Barlow-Medium','BarlowCondensed-SemiBoldItalic'][kind]+'.ttf'),sz)
def logo(d,x,y,s,color):
    # ascending three-stroke A
    for pts in [[(0,74),(54,0),(78,0),(26,74)],[(43,74),(79,24),(103,74),(80,74),(76,62),(68,74)]]:
        d.polygon([(x+a*s,y+b*s)for a,b in pts],color)
def text(d,word,x,y,sz,c,style=0,anchor='mm'):
    f=font(sz,style)
    a,b,r,t=d.textbbox((0,0),word,font=f)
    d.text((x-(a+r)/2,y-(b+t)/2),word,font=f,fill=c)
def motorway(i):
    word,en,route = [
        ('みらい環状','Mirai Loop','C1'),('東ターミナル','East Terminal','E2'),
        ('湾岸方面','Bayshore','B'),('中央公園','Central Park','C1')
    ][i-30]
    green='#006949'
    white='#effff6'
    img=Image.new('RGB',(2048,512),green)
    d=ImageDraw.Draw(img)
    d.rounded_rectangle((26,21,2021,490),38,outline=white,width=14)
    d.ellipse((91,62,479,450),outline=white,width=26)
    text(d,route,285,244,197,white,1)
    f=ImageFont.truetype(SRC/'NotoSansJP.ttf',168)
    f.set_variation_by_axes([670])
    d.text((1074,151),word,font=f,fill=white,anchor='mm',stroke_width=1)
    text(d,en,1074,367,114,white,1)
    for x in [1722,1903]:
        d.line((x,392,x,122),white,41)
        d.polygon([(x-72,172),(x,96),(x+72,172),(x+72,230),(x,163),(x-72,230)],white)
    return img.resize((1024,256),Image.Resampling.LANCZOS)

def banner(i):
    if i in range(30,34): return motorway(i)
    bg,fg,txt,sz,style=[
      (dark,'white','ASTRA',188,0),
      (coral,'white','ASTRA',186,0),
      ('white','#16294a','MONARCH',139,1),
      ('#163442','#b8e2ff','BAY  //  OIL',151,0),
      ('#032cb7','white','ORBITAL',176,1),
      ('#f9be20','#14151a','FORGE',204,0),
      ('#eceeef','#cb102b','TATSUMI',179,1),
      ('#0c3535','#8feaca','SOLARE',169,2),
      ('#24242b','white','H A L C Y O N',130,0),
      ('#080b12',lime,'VERTEX',193,0),
      (dark,'white','AZZURRA',191,0),
      (dark,'white','KIRISAME',182,0),
      (dark,'white','PORT  LUMIA',155,0),
      ('#fbfbfc',dark,'50',227,1),('#fbfbfc',dark,'100',227,1),('#fbfbfc',dark,'150',227,1),
      ('#151b22','#ffce1a','',140,1),(coral,'white','RACING',173,0),
      ('#101521','white','ASTRA',178,0),('white','#172635','GRID   //   01',140,1),
      ('#093258','white','AZZURRA',166,1),('#0e3a35','white','KIRISAME',162,1),
      ('#571f82','white','PORT LUMIA',141,1),(dark,coral,'PIT LANE',171,0),
      (dark,'white','RED  MESA',184,0),(dark,'white','NORDLYS',190,0),(dark,'white','MIRAI',200,0),
      ('#9f2a12','white','RED MESA',158,1),('#104785','white','NORDLYS',172,1),
      ('#101132','#54fffa','M I R A I',169,1),None,None,None,None,
      ('#071632','#53ffff','A E T H E R',148,1),('#c20049','white','NEON  /  FM',153,0),
      ('#061532','#ffffff','SKYBREAK',179,0),('#150e0c','#ffffff','WILDFIRE',186,0),('#06091e','#ffffff','INVERSION',165,0),
      ('#ff3e0b','#ffffff','SKYBREAK',167,1),('#f9be15','#190908','WILDFIRE',164,1),('#3914c2','#64fff6','INVERSION',150,1),
      ('#041923','#6dffef','LAUNCH',185,1),('#ff5d09','#19110c','SPLASH',183,1),('#ff0a68','white','MAGNETIC',167,1),
      ('#053775','#ffffff','AEROSPORT',146,1),('#24212a','#ffe632','RALLY  //  GT',167,0),('#02f1ff','#111639','ZERO   G',171,1),
      (dark,'#74ecff','N I T R O',170,1),('#1864cc','#ffffff','VELOCITY',182,0),('#091526','#ffb300','GOLIATH',178,0),('#300d61','white','APHELION',170,1),
      ('#122556','white','ZEPHYR',190,0),('#170f15','#ffd39b','CALDERA',177,0),('#150633','#eafcff','QUASAR',189,0),
      ('#fffdda','#166197','ZEPHYR',185,1),('#ec3108','#fff4d4','CALDERA',164,1),('#ffaf00','#100817','QUASAR',190,1),
      ('#a01438','white','AFTERBURN',141,1),('#112344','#65fffc','A I R S H O W',149,0),('#11c1aa','#000a21','RECHARGE',151,1),
      ('#501005','#ff9e07','L A V A',184,1),('#c11b5b','white','TURBINE',164,1),('#130b35','#ede0ff','NEBULA',180,1),
      ('#04212b','#defef8','CASCADE',178,0),('#091220','#ffeea1','TYPHOON',174,0),('#181244','white','MERIDIAN',168,0),
      ('#08e0aa','#052128','CASCADE',169,1),('#ffbd0c','#0d1d2b','TYPHOON',164,1),('#5a42ea','#fff0ff','MERIDIAN',154,1),
      ('#ffb613','#241406','SPRINT',178,1),('#00f6ff','#003245','NITRO',180,1),('#f45917','#ffffff','MERGE',184,1),
      ('#024c54','#83ffb7','HYDRO',192,1),('#fa182a','white','HELIX',191,1),('#11233b','white','VECTOR',173,1)
    ][i]
    img=Image.new('RGB',(2048,512),bg)
    d=ImageDraw.Draw(img)
    if i in (0,1,18):
        logo(d,197,100,4.1,coral if i==18 else fg)
        text(d,txt,1260,256,sz*2,fg,style)
    elif i in [70,71,72]:
        d.rounded_rectangle([18,18,2029,493],38,outline=fg,width=14)
        text(d,txt,1024,246,2*sz,fg,style)
        for u in [0,1]:
            x=264+1520*u
            if i==70:
                for n in [80,204,328]:
                    d.polygon([(x-127,n+91),(x,n),(x+127,n+91),(x+127,n+154),(x,n+63),(x-127,n+154)],fg)
            elif i==71:
                d.polygon([(x+38,60),(x+137,60),(x+16,212),(x+128,212),(x-118,456),(x-43,281),(x-147,281)],fg)
            else:
                d.line([(x-116,412),(x-116,348),(x,232),(x+116,348),(x+116,412)],fg,49)
                d.polygon([(x-128,187),(x,59),(x+128,187),(x+35,187),(x+35,246),(x-35,246),(x-35,187)],fg)
    elif i in [10,11,12,24,25,26,36,37,38,52,53,54,64,65,66]:
        for j in range(5):
            for k in range(8):
                if (k+j)%2==0:
                    d.rectangle((75+j*56,32+k*56,131+j*56,88+k*56),fg)
                    d.rectangle((1972-j*56-56,32+k*56,1972-j*56,88+k*56),fg)
        text(d,txt,1024,245,sz*2,fg,style)
    elif i==16:
        for x in (120,600,1080,1560):
            d.polygon([(x,52),(x+159,52),(x+350,256),(x+159,460),(x,460),(x+184,256)],fg)
    elif i in [13,14,15]:
        d.rectangle((48,28,1999,484),outline=dark,width=25)
        text(d,txt,1024,251,sz*2,fg,style)
    else:
        if i in [2,4,7,8]:
            d.line((70,45,1978,45),fg,width=5)
            d.line((70,467,1978,467),fg,width=5)
        if i in [5,9,17,20,21,22,23,27,28,29,*range(39,52),*range(55,64),*range(67,70),73,74,75]:
            for j in [0,1,2]:
                x=14+j*45
                for a in [0,1760]:
                    d.polygon([(a+x+98,40),(a+x+124,40),(a+x+26,472),(a+x,472)],fg)
        text(d,txt,1024,248,sz*2,fg,style)
    return img.resize((1024,256),Image.Resampling.LANCZOS)
def decals():
    # 10 individual glyphs (200 x 320), fascia, rocker and hood marks.
    img=Image.new('RGB',(2048,2048))
    d=ImageDraw.Draw(img)
    for i in range(10):
        text(d,str(i),200+400*(i%5),320+640*(i//5),738,'white')
    logo(d,38,1320,2.36,'white')
    text(d,'ASTRA',610,1408,213,'white')
    text(d,'GT',1216,1408,246,'white')
    text(d,'S P O R T',1700,1408,124,'white',1)
    for i in range(4):d.polygon([(36+i*42,1586),(72+i*42,1586),(124+i*42,1760),(88+i*42,1760)],'white')
    text(d,'VECTOR',539,1673,191,'white',0)
    d.rectangle((892,1586,907,1760),'white')
    text(d,'KAIRO',1217,1673,149,'white',1)
    d.ellipse((1530,1590,1700,1760),outline='white',width=34)
    text(d,'AXIS',1850,1673,151,'white')
    text(d,'R A C I N G   T E A M',530,1900,90,'white',1)
    text(d,'M O T O R S P O R T',1516,1900,92,'white',1)
    with (OUT/'decals.bin').open('wb') as fp:
        texture(fp,img.resize((1024,1024),Image.Resampling.LANCZOS))
def routes():
    with (OUT/'junctions.bin').open('wb') as fp:
        for k in range(16,19):
            img=Image.new('RGB',(1024,1024))
            for j in range(4):img.paste(banner(k*4+j),(0,j*256))
            texture(fp,img)
def build():
    routes()
    decals()
    with (OUT/'graphics.bin').open('wb') as fp:
        for k in range(9):
            img=Image.new('RGB',(1024,1024))
            for j in range(4):img.paste(banner(k*4+j),(0,j*256))
            texture(fp,img)
    with (OUT/'events.bin').open('wb') as fp:
        for k in range(13,16):
            img=Image.new('RGB',(1024,1024))
            for j in range(4):img.paste(banner(k*4+j),(0,j*256))
            texture(fp,img)
    with (OUT/'skyline.bin').open('wb') as fp:
        for k in range(9,13):
            img=Image.new('RGB',(1024,1024))
            for j in range(4):img.paste(banner(k*4+j),(0,j*256))
            texture(fp,img)
    img=Image.new('RGBA',(1024,1024),(0,0,0,0))
    d=ImageDraw.Draw(img)
    d.rounded_rectangle((22,22,1001,1001),199,dark)
    logo(d,94,213,8.1,coral)
    img.save(OUT/'astra.ico',sizes=[(i,i) for i in (16,24,32,48,64,128,256)])
    img.resize((64,64),Image.Resampling.LANCZOS).save(OUT/'icon.png')
if __name__=='__main__':build()
