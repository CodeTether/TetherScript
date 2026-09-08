"""Generate our CC0 static glTF/GLB fixture; no downloaded model or baked image."""
import json, math, struct
from pathlib import Path
ROOT = Path(__file__).parent
blob = bytearray()
views, accessors, meshes = [], [], []
def accessor(values, components, kind, shape):
    while len(blob) % 4: blob.append(0)
    start = len(blob)
    flat = [x for v in values for x in v] if components > 1 else values
    blob.extend(struct.pack('<' + ('f' if kind == 5126 else 'H') * len(flat), *flat))
    views.append({'buffer': 0, 'byteOffset': start, 'byteLength': len(blob)-start})
    a = {'bufferView':len(views)-1, 'componentType':kind, 'count':len(values), 'type':shape}
    if shape == 'VEC3': a.update(min=[min(v[k] for v in values) for k in range(3)], max=[max(v[k] for v in values) for k in range(3)])
    accessors.append(a)
    return len(accessors)-1
def mesh(points, indices, material):
    meshes.append({'primitives':[{'attributes':{'POSITION':accessor(points,3,5126,'VEC3')}, 'indices':accessor(indices,1,5123,'SCALAR'), 'material':material}]})
points=[]; indices=[]
for u in range(48):
    a=2*math.pi*u/48
    for v in range(24):
        b=2*math.pi*v/24; r=0.9+0.27*math.cos(b)
        points.append([r*math.cos(a),0.27*math.sin(b),r*math.sin(a)])
for u in range(48):
    for v in range(24):
        a=u*24+v; b=((u+1)%48)*24+v; c=((u+1)%48)*24+(v+1)%24; d=u*24+(v+1)%24
        indices.extend([a,b,c,a,c,d])
mesh(points,indices,0)
cube=[[-1,-1,-1],[1,-1,-1],[1,1,-1],[-1,1,-1],[-1,-1,1],[1,-1,1],[1,1,1],[-1,1,1]]
faces=[0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,3,7,6,3,6,2,0,4,7,0,7,3,1,2,6,1,6,5]
mesh(cube,faces,1)
mesh(cube,faces,2)
doc={'asset':{'version':'2.0','generator':'tetherscript CC0 native-render fixture'}, 'scene':0, 'scenes':[{'nodes':[0]}], 'nodes':[{'children':[1,2,3,4]}, {'mesh':0,'translation':[0,0.35,0],'rotation':[0.258819,0,0,0.965926]}, {'mesh':1,'scale':[1.5,0.12,1.5],'translation':[0,-0.45,0]}, {'mesh':2,'scale':[0.23,0.5,0.23],'translation':[-1.05,0.15,-0.7]}, {'mesh':2,'scale':[0.23,0.3,0.23],'translation':[1.05,-0.03,0.7]}], 'meshes':meshes, 'materials':[{'pbrMetallicRoughness':{'baseColorFactor':c,'metallicFactor':0,'roughnessFactor':1}} for c in [[1,.32,.04,1],[.035,.12,.2,1],[.04,.7,.55,1]]], 'accessors':accessors,'bufferViews':views,'buffers':[{'byteLength':len(blob)}]}
def glb(document, binary):
    js=json.dumps(document,separators=(',',':')).encode(); js+=b' '*((-len(js))%4)
    binary=bytes(binary)+b'\0'*((-len(binary))%4)
    return struct.pack('<III',0x46546c67,2,28+len(js)+len(binary))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(binary),0x004e4942)+binary
(ROOT/'gltf_scene.glb').write_bytes(glb(doc,blob))
(ROOT/'gltf_scene.bin').write_bytes(blob)
doc['buffers'][0]['uri']='gltf_scene.bin'
(ROOT/'gltf_scene.gltf').write_text(json.dumps(doc,indent=2)+'\n')
print('wrote glTF/GLB scene with', len(indices)//3+36, 'triangles')
