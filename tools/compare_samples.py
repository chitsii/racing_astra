"""Compare the same rendered poses with native, temporal and 2x2 spatial sampling."""
from pathlib import Path
import sys
import cv2
import numpy as np
root=Path(__file__).resolve().parent.parent/'shots'
cv2.setNumThreads(1)
for stem in sys.argv[1:]:
    ref=stem if (root/f'{stem}0.png').exists() else 'aa'+stem[-1]
    off,taa,reference=[cv2.imread(str(root/f'{name}.png'),0).astype(np.float32)/255 for name in (ref+'0',stem+'1',ref+'2')]
    def measure(a):
        d=abs(reference-a)
        lap=lambda im: cv2.Laplacian(im,cv2.CV_32F)
        edge=abs(lap(a)-lap(reference))
        hi=np.sqrt((lap(a)**2).mean()/(lap(reference)**2).mean())
        return np.array([d.mean()*255,(d*d).mean()**.5*255,edge.mean()*255,hi,(d>.1).mean()*100])
    print(stem,'MAE / RMSE / edge error / relative high frequencies / large misses %')
    for method,im in [('native',off),('temporal',taa)]:
        print(method,measure(im).round(3))
