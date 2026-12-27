"""Cut the original 48 kHz tracks into a PCM bank with aligned loop seams."""
from pathlib import Path
import numpy as np
from scipy.io import wavfile
from scipy.signal import butter,sosfilt,correlate
import struct

ROOT=Path(__file__).resolve().parent.parent
SRC=ROOT/'source_art'
def read(sec):
    rate,wav=wavfile.read(next(SRC.glob('music-'+str(sec)+'s-*.wav')))
    assert rate==48000
    return wav.astype(np.float64).mean(axis=1)/32768
bank=[]
def clip(name,src,start,end,*,loop=0,roll=36,trim=False):
    wav=src[round(start*48000):round(end*48000)].copy()
    wav=sosfilt(butter(2,roll,fs=48000,btype='high',output='sos'),wav)
    if trim:
        gate=abs(wav)>.168*max(abs(wav))
        wav=wav[max(0,gate.argmax()-125):]
    if loop:
        n=round(loop*48000)
        tail=wav[-n:]
        shift=correlate(wav[:n+4500],tail,mode='valid').argmax()
        wav=wav[shift:]
        s=np.linspace(0,1,n)
        wav[-n:]=wav[-n:]*np.cos(s*np.pi*.5)+wav[:n]*np.sin(s*np.pi*.5)
        wav=wav[n:]
    else:
        k=min(len(wav)//3,2880)
        wav[-k:]*=np.linspace(1,0,k)
        wav[:100]*=np.linspace(0,1,100)
    wav*=min(.93/max(abs(wav)),.20/np.std(wav))
    bank.append((wav*32767).astype('<i2'))
    print(f'{name:10s}  {len(wav)/48000:.3f}s  rms={np.std(wav):.3f}')
metal,engine,classic,tires=map(read,[12.5,19,14,11])
clip('hit1',metal,4.61,5.10,trim=True)
clip('hit2',metal,5.10,5.77,trim=True)
clip('hit3',metal,6.94,7.67,trim=True)
clip('rail',metal,7.48,8.61,loop=.12,roll=220)
clip('idle',classic,1.03,3.82,loop=.113)
clip('cam',engine,3.10,4.90,loop=.071)
clip('race',engine,6.19,9.80,loop=.142)
clip('pop',engine,17.07,17.53,trim=True)
clip('tyres',tires,.73,4.65,loop=.17,roll=155)
hits=read(16.6)
for name,a,b in [('slam',.15,1.12),('knock',3.39,4.6),('double',6.67,7.91),('clang',9.68,11.24),('ring',13.18,14.87)]:
    clip(name,hits,a,b,trim=True)
clip('uneven idle',read(17.1),9.6,14.9,loop=.18,roll=40)
clip('straight6',read(17.5),12.9,15.12,loop=.142,roll=48)
clip('v8',read(13.1),6.9,12.95,loop=.19,roll=36)
clip('turbo4',read(17.3),10.22,15.6,loop=.175,roll=55)
clip('lm8',read(10.4),3.83,9.77,loop=.245,roll=67)
clip('v12',read(17.7),8.3,14.5,loop=.183,roll=60)
air=read(9.2)
clip('wastegate',air,.64,1.33,trim=True,roll=390)
clip('flutter',air,5.17,6.24,trim=True,roll=170)
clip('stand',read(15.4),.25,13.82,loop=.48,roll=130)
clip('nitrous',read(2.4),0,2.21,trim=True,roll=39)
clip('landing',read(1.7),0,1.33,trim=True,roll=28)
clip('aero',read(2.2),0,1.86,trim=True,roll=62)
clip('hoop',read(1.3),0,1.28,trim=True,roll=220)
clip('gravel',read(8.4),.066,6.13,loop=.462,roll=88)
clip('water',read(3.2),0,2.91,trim=True,roll=85)
clip('maglev',read(7.2),.49,6.24,loop=.368,roll=28)
clip('falls',read(11.7),.116,10.77,loop=.717,roll=26)
clip('turbine',read(10.9),.331,9.24,loop=.536,roll=27)
clip('thunder',read(7.9),0,6.74,trim=True,roll=22)
clip('surge',read(14.6),.1,13.03,loop=1.116,roll=31)
clip('train',read(3.7),0,3.57,roll=41)
# Short unpitched transients from the airborne session. Keep hard edges
# on the two pistons so they read through a full-speed field.
battle=read(8.7)
clip('lift',battle,0,.47,roll=70)
clip('stomp',battle,1.35,1.85,trim=True,roll=24)
clip('piston',battle,2.8,3.32,trim=True,roll=35)
clip('flare',battle,4.29,5.09,trim=True,roll=240)
clip('sparks',battle,5.76,6.53,trim=True,roll=800)
assert len(bank)==40
target=ROOT/'assets'/'engine.bin'
with target.open('wb') as f:
    f.write(b'FX05')
    for wav in bank:
        f.write(struct.pack('<I',len(wav)))
        f.write(wav.tobytes())
