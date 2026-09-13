"""Generate a CC0 scene combining opaque PBR, cutouts and overlapping transparency."""
import json,struct
from pathlib import Path
from PIL import Image,ImageDraw
root=Path(__file__).parent
doc=json.loads((root/'gltf_pbr_scene.gltf').read_text());blob=bytearray((root/'gltf_pbr_scene.bin').read_bytes())
def view(raw):
    while len(blob)%4:blob.append(0)
    start=len(blob);blob.extend(raw);doc['bufferViews'].append({'buffer':0,'byteOffset':start,'byteLength':len(raw)})
    return len(doc['bufferViews'])-1
def accessor(values,shape,kind=5126):
    flat=[x for v in values for x in v] if shape!='SCALAR' else values
    a={'bufferView':view(struct.pack('<'+('f' if kind==5126 else 'H')*len(flat),*flat)),'componentType':kind,'count':len(values),'type':shape}
    if shape=='VEC3':a.update(min=[min(v[i] for v in values)for i in range(3)],max=[max(v[i]for v in values)for i in range(3)])
    doc['accessors'].append(a);return len(doc['accessors'])-1
pos=accessor([[-1,1,0],[1,1,0],[1,-1,0],[-1,-1,0]],'VEC3');uv=accessor([[0,0],[1,0],[1,1],[0,1]],'VEC2');idx=accessor([0,2,1,0,3,2],'SCALAR',5123)
mask=Image.new('RGBA',(128,128),(40,220,90,0));draw=ImageDraw.Draw(mask)
for y in range(4):
    for x in range(4):draw.ellipse((x*32+3,y*32+3,x*32+29,y*32+29),fill=(40,220,90,255))
mask.save(root/'gltf_alpha_mask.png');doc['images']=[{'bufferView':view((root/'gltf_alpha_mask.png').read_bytes()),'mimeType':'image/png'}];doc['textures']=[{'source':0,'sampler':0}];doc['samplers']=[{'wrapS':33071,'wrapT':33071,'magFilter':9728,'minFilter':9728}]
doc['nodes']=[{'mesh':0,'scale':[0.65,0.65,0.65]}];doc['materials'][0]['pbrMetallicRoughness']['roughnessFactor']=0.35
for color,mode,position,scale in [([.08,.16,.25,1],'OPAQUE',[0,0,-1],[1.65,1.1,1]),([1,1,1,1],'MASK',[-.9,0,.4],[.55,.9,1]),([1,.04,.04,.35],'BLEND',[-.2,.1,1],[.72,.85,1]),([.02,1,1,.45],'BLEND',[.45,-.05,.75],[.7,.72,1])]:
    m={'alphaMode':mode,'doubleSided':True,'extensions':{'KHR_materials_unlit':{}},'pbrMetallicRoughness':{'baseColorFactor':color,'metallicFactor':0,'roughnessFactor':1}}
    if mode=='MASK':m['pbrMetallicRoughness']['baseColorTexture']={'index':0};m['alphaCutoff']=0.5
    mi=len(doc['materials']);doc['materials'].append(m);mesh=len(doc['meshes']);doc['meshes'].append({'primitives':[{'attributes':{'POSITION':pos,'TEXCOORD_0':uv},'indices':idx,'material':mi}]});doc['nodes'].append({'mesh':mesh,'translation':position,'scale':scale})
doc['scenes']=[{'nodes':[3,4,0,2,1]}];doc['scene']=0;doc['buffers']=[{'byteLength':len(blob)}];doc['asset']['generator']='tetherscript CC0 alpha-mode scene'
js=json.dumps(doc,separators=(',',':')).encode();js+=b' '*((-len(js))%4);binary=bytes(blob)+b'\0'*((-len(blob))%4)
glb=struct.pack('<III',0x46546c67,2,28+len(js)+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary
(root/'gltf_alpha_scene.glb').write_bytes(glb);(root/'gltf_alpha_scene.bin').write_bytes(blob);doc['buffers'][0]['uri']='gltf_alpha_scene.bin';(root/'gltf_alpha_scene.gltf').write_text(json.dumps(doc,indent=2)+'\n')
print('generated 536-triangle alpha-mode GLB/glTF scene')
