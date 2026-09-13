"""Generate CC0 texture fixtures; requires Pillow only when regenerating assets."""
import base64, io, json, math, struct
from pathlib import Path
from PIL import Image, ImageDraw
root=Path(__file__).parent
doc=json.loads((root/'gltf_scene.gltf').read_text()); blob=bytearray((root/'gltf_scene.bin').read_bytes())
def append(data):
    while len(blob)%4: blob.append(0)
    offset=len(blob); blob.extend(data); doc['bufferViews'].append({'buffer':0,'byteOffset':offset,'byteLength':len(data)})
    return len(doc['bufferViews'])-1
def accessor(values, kind, shape):
    n={'VEC2':2,'VEC3':3,'SCALAR':1}[shape]; flat=[x for v in values for x in v] if n>1 else values
    view=append(struct.pack('<'+('f' if kind==5126 else 'H')*len(flat),*flat)); a={'bufferView':view,'componentType':kind,'count':len(values),'type':shape}
    if shape=='VEC3': a.update(min=[min(v[k] for v in values) for k in range(3)],max=[max(v[k] for v in values) for k in range(3)])
    doc['accessors'].append(a); return len(doc['accessors'])-1
points=[]; uv=[]; indices=[]
for u in range(49):
    for v in range(25):
        a=2*math.pi*u/48; b=2*math.pi*v/24; r=.9+.27*math.cos(b)
        points.append([r*math.cos(a),.27*math.sin(b),r*math.sin(a)]); uv.append([u/48*3,v/24])
for u in range(48):
    for v in range(24):
        a=u*25+v; b=(u+1)*25+v; indices.extend([a,b+1,b,a,a+1,b+1])
doc['meshes'][0]['primitives'][0].update(attributes={'POSITION':accessor(points,5126,'VEC3'),'TEXCOORD_0':accessor(uv,5126,'VEC2')},indices=accessor(indices,5123,'SCALAR'))
checker=Image.new('RGB',(128,128)); draw=ImageDraw.Draw(checker)
for y in range(8):
    for x in range(8): draw.rectangle((x*16,y*16,x*16+15,y*16+15),fill=(245,190,35) if (x+y)%2 else (15,75,130))
draw.rectangle((0,0,127,15),fill=(235,65,50)); draw.text((20,3),'TETHERSCRIPT',fill='white')
checker.save(root/'gltf_checker.png'); encoded=io.BytesIO(); checker.save(encoded,format='PNG')
doc['images']=[{'bufferView':append(encoded.getvalue()),'mimeType':'image/png'}]; doc['samplers']=[{'wrapS':10497,'wrapT':10497,'magFilter':9729,'minFilter':9987}]; doc['textures']=[{'source':0,'sampler':0}]
doc['materials'][0]['pbrMetallicRoughness'].update(baseColorFactor=[1,1,1,1],baseColorTexture={'index':0})
photo=Image.new('RGB',(32,32)); photo.putdata([(x*8,y*8,120) for y in range(32) for x in range(32)]); photo.save(root/'gltf_gradient.jpg',quality=95,subsampling=0)
doc['asset']['generator']='tetherscript CC0 textured torus fixture'; doc['buffers']=[{'byteLength':len(blob)}]
def glb(d,b):
    j=json.dumps(d,separators=(',',':')).encode(); j+=b' '*((-len(j))%4); b=bytes(b)+b'\0'*((-len(b))%4)
    return struct.pack('<III',0x46546c67,2,28+len(j)+len(b))+struct.pack('<II',len(j),0x4e4f534a)+j+struct.pack('<II',len(b),0x004e4942)+b
(root/'gltf_textured.glb').write_bytes(glb(doc,blob))
import copy
jpegdoc=copy.deepcopy(doc); jpegdata=(root/'gltf_gradient.jpg').read_bytes(); view=append(jpegdata); jpegdoc['bufferViews']=doc['bufferViews'].copy(); jpegdoc['images']=[{'bufferView':view,'mimeType':'image/jpeg'}]; jpegdoc['buffers']=[{'byteLength':len(blob)}]
(root/'gltf_textured_jpeg.glb').write_bytes(glb(jpegdoc,blob))
doc['buffers'][0]['byteLength']=len(blob)
doc['buffers'][0]['uri']='gltf_textured.bin'; (root/'gltf_textured.bin').write_bytes(blob)
doc['images'][0]={'uri':'gltf_checker.png','mimeType':'image/png'}
(root/'gltf_textured.gltf').write_text(json.dumps(doc,indent=2)+'\n')
print('generated textured glTF/GLB and PNG/JPEG fixtures')
