import numpy as np, ctypes as c
from PIL import Image,ImageFilter
fn=c.CDLL('./shade.dylib').render
N=160
for hero in range(3):
 a=np.load(f'{hero}.npy')
 atlas=Image.new('RGBA',(12*N,16*N))
 for k,mesh in enumerate(a):
  for d in range(8):
   b=np.zeros((N*2,N*2,4),dtype='uint8')
   fn(len(mesh),c.c_void_p(mesh.ctypes.data),c.c_void_p(b.ctypes.data),N*2,c.c_float(d*np.pi/4))
   im=Image.fromarray(b).resize((N,N),Image.Resampling.LANCZOS)
   alpha=im.getchannel('A')
   halo=Image.new('RGBA',im.size,(16,13,23,255));halo.putalpha(alpha.filter(ImageFilter.MaxFilter(3)).point(lambda v:v*.69))
   halo.alpha_composite(im)
   atlas.paste(halo,((k%12)*N,(k//12*8+d)*N))
 atlas.save(f'hero{hero}.png')
 atlas.crop((0,0,N,8*N)).save(f'look{hero}.png')
