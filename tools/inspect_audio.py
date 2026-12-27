"""Inspect source transients and harmonic peaks before selecting engine loop points."""
import numpy as np,sys
from scipy.io import wavfile
from scipy.signal import find_peaks
from pathlib import Path
for f in sys.argv[1:]:
    rate,s=wavfile.read(f)
    s=s.astype(float)/32768
    if s.ndim>1:s=s.mean(axis=1)
    print(f,rate,len(s)/rate)
    for i in range(0,len(s),rate):
        sn=s[i:i+rate]
        env=[max(abs(v)) for v in np.array_split(sn,10)]
        p=np.abs(np.fft.rfft(sn*np.hanning(len(sn)),rate))
        peaks=find_peaks(p,distance=12)[0]
        print('%02d'%int(i/rate),''.join('%02d '%min(99,int(100*v)) for v in env),' '.join(str(a)for a in sorted(peaks,key=lambda t:-p[t])[:6]))
