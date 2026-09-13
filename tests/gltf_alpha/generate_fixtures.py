"""Generate CC0 coverage fixtures; Pillow is only needed for regeneration."""
import base64, json, struct
from pathlib import Path
from PIL import Image
root=Path(__file__).parent
doc=json.loads((root/'../gltf_textures/quad.gltf').read_text())
doc['images']=[];doc['textures']=[]
doc['materials']=[{'alphaMode':'OPAQUE','pbrMetallicRoughness':{'baseColorFactor':[0,0,1,1],'metallicFactor':0,'roughnessFactor':1}},
                  {'alphaMode':'BLEND','pbrMetallicRoughness':{'baseColorFactor':[1,0,0,0.5],'metallicFactor':0,'roughnessFactor':1}}]
doc['meshes']=[{'primitives':[{'attributes':{'POSITION':0,'TEXCOORD_0':1},'indices':2,'material':i}]} for i in range(2)]
doc['nodes']=[{'mesh':0,'translation':[0,0,-0.5],'scale':[2,2,1]},{'mesh':1}]
doc['scenes'][0]['nodes']=[1,0]
(root/'panels.gltf').write_text(json.dumps(doc,indent=2)+'\n')
mask=Image.new('RGBA',(2,2));mask.putdata([(255,255,255,a) for a in [0,128,255,64]]);mask.save(root/'cutoff.png')
Image.new('RGBA',(1,1),(255,255,255,64)).save(root/'quarter.png')
Image.new('RGBA',(1,1),(255,255,255,255)).save(root/'opaque.png')
print('generated opaque/blended geometry and alpha textures')
