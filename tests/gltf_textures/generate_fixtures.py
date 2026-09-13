"""Generate tiny CC0 PNG/JPEG fixtures with known texel coordinates and colors."""
import base64, json, struct
from pathlib import Path
from PIL import Image
root=Path(__file__).parent
raw=struct.pack('<12f',-1,1,0,1,1,0,1,-1,0,-1,-1,0)+struct.pack('<8f',0,0,1,0,1,1,0,1)+struct.pack('<6H',0,2,1,0,3,2)
doc={'asset':{'version':'2.0'},'scene':0,'scenes':[{'nodes':[0]}],'nodes':[{'mesh':0}],
     'meshes':[{'primitives':[{'attributes':{'POSITION':0,'TEXCOORD_0':1},'indices':2,'material':0}]}],
     'materials':[{'pbrMetallicRoughness':{'baseColorFactor':[1,1,1,1],'baseColorTexture':{'index':0}}}],
     'images':[{'uri':'image.png'}],'textures':[{'source':0,'sampler':0}],
     'samplers':[{'magFilter':9728,'minFilter':9728,'wrapS':33071,'wrapT':33071}],
     'buffers':[{'byteLength':len(raw),'uri':'data:application/octet-stream;base64,'+base64.b64encode(raw).decode()}],
     'bufferViews':[{'buffer':0,'byteOffset':0,'byteLength':48},{'buffer':0,'byteOffset':48,'byteLength':32},{'buffer':0,'byteOffset':80,'byteLength':12}],
     'accessors':[{'bufferView':0,'componentType':5126,'count':4,'type':'VEC3','min':[-1,-1,0],'max':[1,1,0]},
                  {'bufferView':1,'componentType':5126,'count':4,'type':'VEC2'},{'bufferView':2,'componentType':5123,'count':6,'type':'SCALAR'}]}
(root/'quad.gltf').write_text(json.dumps(doc,indent=2)+'\n')
q=Image.new('RGBA',(2,2));q.putdata([(255,0,0,255),(0,255,0,255),(0,0,255,255),(255,255,255,255)]);q.save(root/'quadrants.png')
Image.new('RGB',(1,1),(128,128,128)).save(root/'gray.png')
Image.new('RGB',(8,8),(128,128,128)).save(root/'gray.jpg',quality=100,subsampling=0)
Image.new('L',(8,8),128).save(root/'gray-luma.jpg',quality=100)
checker=Image.new('RGB',(8,8));checker.putdata([((255,)*3 if (x+y)%2 else (0,)*3) for y in range(8) for x in range(8)]);checker.save(root/'checker.png')
Image.new('RGBA',(4097,1),(0,0,0,255)).save(root/'oversized.png')
Image.new('RGB',(4,4),(255,255,255)).save(root/'budget.png')
p=Image.new('P',(2,1));p.putpalette([255,0,0,0,255,0]+[0]*762);p.putdata([0,1]);p.save(root/'palette.png')
Image.new('LA',(1,1),(128,64)).save(root/'gray-alpha.png')
print('generated quad and bounded image fixtures')
