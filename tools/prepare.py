"""Reproducible runtime pack. Raw downloads and audio masters live in source_art."""
from geometry import SRC,OUT,ROOT
from fetch_sources import surfaces,regional,rally,fire,river,harbor
import os,sys,math,struct,shutil,subprocess,json
from PIL import Image,ImageDraw,ImageFont
import ispc_texcomp as bc
import numpy as np
import cv2

trees=['island_tree_01','island_tree_02','tree_small_02','jacaranda_tree','fir_tree_01','pine_tree_01','grass_medium_01','shrub_01','shrub_03']
def texture(fp,img,leaf=False,alpha=False):
    img=img.convert('RGBA').resize((1024,1024),Image.Resampling.LANCZOS)
    settings=bc.BC7EncSettings.from_profile('alpha_fast' if leaf or alpha else 'fast')
    for step in range(9):
        w=img.width
        pixels=np.array(img)
        if leaf:
            # preserve coverage of subpixel leaves when mip filtering
            pixels[:,:,3]=np.clip(pixels[:,:,3].astype('f4')*(1+min(2.5,step*.32)),0,255)
        block=bc.compress_blocks_bc7(bc.RGBASurface(pixels.tobytes(),w,w),settings)
        assert len(block)==w*w
        fp.write(block)
        if w>4:img=img.resize((w//2,w//2),Image.Resampling.BOX)
def land(keys=surfaces,target='land.bin'):
    with (OUT/target).open('wb') as f:
        normal=[]
        for key in keys:
            p=SRC/key
            d=np.array(Image.open(p/'Diffuse.jpg').convert('RGB').resize((1024,1024),Image.Resampling.LANCZOS)).astype(float)
            n=np.array(Image.open(p/'nor_gl.jpg').convert('RGB').resize((1024,1024),Image.Resampling.LANCZOS))
            if (p/'arm.jpg').exists():
                q=np.array(Image.open(p/'arm.jpg').convert('RGB').resize((1024,1024),Image.Resampling.LANCZOS))
                d*=.55+.45*q[:,:,:1].astype(float)/255
                n[:,:,2]=q[:,:,1]
            else:n[:,:,2]=165
            rgb=np.clip(d,0,255).astype('u1')
            print(key,np.round(d.mean(axis=(0,1))),flush=True)
            texture(f,Image.fromarray(rgb))
            normal.append(Image.fromarray(n))
        for img in normal:texture(f,img)

def rainforest():land(river,'river.bin')

def basalt():land(fire,'basalt.bin')

def marine():land(harbor,'harbor.bin')

def offroad():land(rally,'rally.bin')

def region():land(regional,'region.bin')

def foliage():
    print('Plant aspects')
    with (OUT/'grove.bin').open('wb') as f:
        for key in trees:
            p=SRC/key
            a,b=json.loads((p/'aspect.json').read_text())
            print(key,a/b,flush=True)
            for k in [0,1]:
                texture(f,Image.open(p/f'leaf{k}_0.png'),True)
                tex=Image.new('RGBA',(1024,1024))
                for j in range(4):
                    im=Image.open(p/f'leaf{k}_{j}.png').resize((512,512),Image.Resampling.LANCZOS)
                    tex.paste(im,(512*(j%2),512*(j//2)))
                texture(f,tex,True)
                img=Image.open(p/f'leaf{k}_0_n.png')
                texture(f,img,False)

def fonts():
    from fontTools.ttLib import TTFont
    from fontTools import subset
    from fontTools.varLib.instancer import instantiateVariableFont
    for k in ['BarlowCondensed-BoldItalic.ttf','Barlow-Bold.ttf','Barlow-Medium.ttf','barlow-OFL.txt','barlowcondensed-OFL.txt','notosansjp-OFL.txt']:
        shutil.copyfile(SRC/k,OUT/k)
    chars=''.join(p.read_text('utf8') for p in (ROOT/'src').rglob('*.rs')) + ''.join(chr(i) for i in range(0x3000,0x3100))+'レース結果設定選択開始戻決定順位周回数難易度車種色走行操作応答完了優勝練習表示変更次前写真信号保存走距離獲得高速道路夜天気雨晴風雲時間昼夕暮海岸山港星名月日秒中自動手速転駆動制御補助記録更新自己最高新確認音量影通信安定性視点出力画面再生一時停止最初終了無効有接続標準強弱切消総合目指種類大会予選戦線矢印向移点赤緑黄青速計減速加車両周回走順位開始長押上左右下戻曲難初級上級最速危険方向走路外逆走変更'
    opts=subset.Options()
    opts.layout_features=[]
    font=TTFont(SRC/'NotoSansJP.ttf')
    sub=subset.Subsetter(options=opts);sub.populate(text=chars+''.join(chr(i) for i in range(32,127)))
    sub.subset(font)
    font=instantiateVariableFont(font,{'wght':610})
    for record in font['name'].names:
        if record.nameID in (1,4,6,16,17):
            record.string='Astra UI JP'.encode(record.getEncoding())
    font.save(OUT/'UIJP.ttf')

def soundtrack():
    for key,duration in [('horizon',120),('velocity',166),('altitude',155),('afterglow',162),('redline',147),('polar',159),('zero',168),('aero',159),('basalt',154),('magnet',173),('zephyr',171),('furnace',166),('quasar',175),('cascade',172),('typhoon',174),('meridian',178)]:
        if len(sys.argv)>2 and key not in sys.argv[2:] and sys.argv[1]=='score':continue
        if key in ('velocity','furnace'):
            p=SRC/('music-166s-4008234ac20c.wav' if key=='velocity' else 'music-166s-2f98e64b245d.wav')
        elif key in ('aero','polar'):
            p=SRC/('music-159s-2c196fcd0e59.wav' if key=='aero' else 'music-159s-50af71fc83ce.wav')
        else:
            p=next(SRC.glob(f'music-{duration}s-*.wav'))
        filt=f'afade=t=in:st=0:d=0.18,afade=t=out:st={duration-2.4}:d=2.4'
        if key=='cascade':
            filt+=',asplit=2[a][b];[a]atrim=end=59.23[l];[b]atrim=start=60.99,asetpts=PTS-STARTPTS[r];[l][r]acrossfade=d=0.56:c1=qsin:c2=hsin'
        if key=='typhoon':
            filt+=',asplit=3[a][b][c];[a]atrim=end=28.35[l];[b]atrim=start=30.23:end=59.23,asetpts=PTS-STARTPTS[m];[c]atrim=start=60.46,asetpts=PTS-STARTPTS[r];[l][m]acrossfade=d=0.31:c1=qsin:c2=hsin[lm];[lm][r]acrossfade=d=0.58:c1=qsin:c2=qsin'
        if key=='aero':
            filt+=',asplit=2[a][b];[a]atrim=end=57.86[l];[b]atrim=start=89.92,asetpts=PTS-STARTPTS[r];[l][r]acrossfade=d=1.83:c1=qsin:c2=hsin'
        if key=='zephyr':
            filt+=',asplit=2[a][b];[a]atrim=end=100.71[l];[b]atrim=start=126.19,asetpts=PTS-STARTPTS[r];[l][r]acrossfade=d=3.15:c1=qsin:c2=qsin'
        if key=='altitude':
            filt+=',asplit=2[a][b];[a]atrim=end=57.84[l];[b]atrim=start=63.61,asetpts=PTS-STARTPTS[r];[l][r]acrossfade=d=0.32'
        if key=='polar':
            filt+=',asplit=2[a][b];[a]atrim=end=58.2[l];[b]atrim=start=66.49,asetpts=PTS-STARTPTS[r];[l][r]acrossfade=d=0.42'
        filt+=',loudnorm=I=-19:TP=-1.8:LRA=9'
        subprocess.run(['ffmpeg','-v','error','-y','-i',str(p),'-filter_complex',filt,'-ar','48000','-c:a','libvorbis','-q:a','6',str(OUT/(key+'.ogg'))],check=True)

if __name__=='__main__':
    OUT.mkdir(exist_ok=True)
    if sys.argv[1:2]==['score']:
        soundtrack()
        sys.exit(0)
    for command in sys.argv[1:] or ['land','region','offroad','basalt','rainforest','marine','foliage','fonts','soundtrack']:
        {'land':land,'region':region,'offroad':offroad,'basalt':basalt,'rainforest':rainforest,'marine':marine,'foliage':foliage,'fonts':fonts,'soundtrack':soundtrack}[command]()
