"""Generate a CC0 material-comparison glTF/GLB with outward winding and normals."""
import json,math,struct
from pathlib import Path
root=Path(__file__).parent; blob=bytearray();views=[];accessors=[]
def accessor(values,shape,kind=5126):
    while len(blob)%4:blob.append(0)
    start=len(blob);flat=[x for v in values for x in v] if shape!='SCALAR' else values
    blob.extend(struct.pack('<'+('f' if kind==5126 else 'H')*len(flat),*flat))
    views.append({'buffer':0,'byteOffset':start,'byteLength':len(blob)-start})
    a={'bufferView':len(views)-1,'componentType':kind,'type':shape,'count':len(values)}
    if shape=='VEC3':a.update(min=[min(v[i] for v in values) for i in range(3)],max=[max(v[i] for v in values) for i in range(3)])
    accessors.append(a);return len(accessors)-1
points=[];uv=[];indices=[]
for v in range(13):
    theta=math.pi*v/12
    for u in range(25):
        phi=2*math.pi*u/24;points.append([math.sin(theta)*math.cos(phi),math.cos(theta),math.sin(theta)*math.sin(phi)]);uv.append([u/24,v/12])
for v in range(12):
    for u in range(24):
        a=v*25+u;b=a+25
        if v>0:indices.extend([a,a+1,b])
        if v<11:indices.extend([a+1,b+1,b])
attributes={'POSITION':accessor(points,'VEC3'),'NORMAL':accessor(points,'VEC3'),'TEXCOORD_0':accessor(uv,'VEC2')};idx=accessor(indices,'SCALAR',5123)
materials=[];meshes=[];nodes=[]
for row in range(2):
    for col,roughness in enumerate([0.12,0.4,0.85]):
        material=len(materials);color=[0.9,0.55,0.12,1] if row==0 else [0.1,0.4,0.85,1]
        materials.append({'name':f'metal-{row==0}-roughness-{roughness}','pbrMetallicRoughness':{'baseColorFactor':color,'metallicFactor':1 if row==0 else 0,'roughnessFactor':roughness}})
        meshes.append({'primitives':[{'attributes':attributes,'indices':idx,'material':material}]})
        nodes.append({'mesh':material,'translation':[(col-1)*1.4,(1-row)*1.4,0],'scale':[0.58,0.58,0.58]})
doc={'asset':{'version':'2.0','generator':'tetherscript CC0 metallic-roughness scene'},'scene':0,'scenes':[{'nodes':list(range(6))}],'nodes':nodes,'meshes':meshes,'materials':materials,'accessors':accessors,'bufferViews':views,'buffers':[{'byteLength':len(blob)}]}
js=json.dumps(doc,separators=(',',':')).encode();js+=b' '*((-len(js))%4);blob+=b'\0'*((-len(blob))%4)
glb=struct.pack('<III',0x46546c67,2,28+len(js)+len(blob))+struct.pack('<II',len(js),0x4e4f534a)+js+struct.pack('<II',len(blob),0x004e4942)+blob
(root/'gltf_pbr_scene.glb').write_bytes(glb)
(root/'gltf_pbr_scene.bin').write_bytes(blob);doc['buffers'][0]['uri']='gltf_pbr_scene.bin'
(root/'gltf_pbr_scene.gltf').write_text(json.dumps(doc,indent=2)+'\n')
print('generated',len(indices)//3*6,'triangles in six PBR spheres')
