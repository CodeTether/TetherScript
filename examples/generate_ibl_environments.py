"""Generate two deterministic CC0 Radiance HDR environments; no external assets."""
import math,struct
from pathlib import Path
root=Path(__file__).parent/'environments';root.mkdir(exist_ok=True)
width,height=256,128
def rgbe(rgb):
    value=max(rgb)
    if value<1e-32:return bytes(4)
    mantissa,exponent=math.frexp(value);scale=mantissa*256/value
    return bytes([min(255,int(v*scale)) for v in rgb]+[exponent+128])
def write(name,shade):
    data=bytearray(f'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {height} +X {width}\n'.encode())
    for y in range(height):
        row=[rgbe(shade((x+.5)/width,(y+.5)/height)) for x in range(width)]
        data.extend([2,2,width>>8,width&255])
        for channel in range(4):
            for start in range(0,width,128):data.append(128);data.extend(p[channel] for p in row[start:start+128])
    (root/name).write_bytes(data)
def studio(u,v):
    base=[.04,.09,.18] if v<.55 else [.02,.025,.04]
    if .52<u<.61 and .18<v<.62:return [8.,8.,8.]
    if .8<u<.91 and .25<v<.5:return [.8,2.,5.]
    if .1<u<.19 and .32<v<.62:return [3.,1.2,.3]
    return base
def sunset(u,v):
    if (u-.77)**2+((v-.38)*.65)**2<.00065:return [20.,12.,3.]
    horizon=math.exp(-((v-.52)/.13)**2)
    return [.07+2*horizon,.08+.5*horizon,.16+.07*horizon] if v<.62 else [.09,.025,.012]
write('studio.hdr',studio);write('sunset.hdr',sunset)
print('generated CC0 studio.hdr and sunset.hdr')
