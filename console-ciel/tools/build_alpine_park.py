"""Rebuild with blender -b --python tools/build_alpine_park.py -- --project ."""
import math
import random
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from build_campus_3d import (bpy, box, cylinder, ell, pipe, bench, clear,
                            material, save, zones, out, xyz, finish, json)

clear()
rnd = random.Random(73)
material("meadow", (.27,.44,.20))
material("trail", (.66,.53,.35))
material("alpine", (.32,.39,.39))
material("blossom", (.70,.33,.51))
material("needles", (.09,.28,.19))

def altitude(z):
    t = min(1, max(0, (-z-4)/18))
    return 5*t*t*(3-2*t)

verts = [xyz((x,altitude(z),z)) for z in range(-28,23) for x in range(-22,23)]
faces = [(i,i+45,i+46,i+1) for row in range(50) for col in range(44) for i in [45*row+col]]
mesh = bpy.data.meshes.new("Hillside")
mesh.from_pydata(verts,[],faces)
obj = bpy.data.objects.new("Hillside",mesh)
bpy.context.collection.objects.link(obj)
finish(obj,"Hillside","meadow")
# The path bends across the slope toward the overlook.
verts=[]
for z in range(-25,21):
    centre = 3*math.sin(z/6)
    verts.extend(xyz((centre+side,altitude(z)+.025,z)) for side in (-1.35,1.35))
mesh=bpy.data.meshes.new("Gravel")
mesh.from_pydata(verts,[],[(i,i+2,i+3,i+1) for i in range(0,len(verts)-2,2)])
obj=bpy.data.objects.new("Gravel",mesh)
bpy.context.collection.objects.link(obj)
finish(obj,"Gravel","trail")

def tree(x,z):
    y=altitude(z)
    h=rnd.uniform(2.4,4.2)
    cylinder("Trunk",(x,y+h*.32,z),.16,h*.64,"wood")
    for t in (0,.23,.42):
        cylinder("Pine",(x,y+h*(.55+t),z),h*(.28-.31*t),h*.60,"needles",0)

for i in range(44):
    z=rnd.uniform(-26,20)
    x=rnd.choice((-1,1))*rnd.uniform(12,21)
    tree(x,z)
# A continuous massif with irregular spurs and an uneven snow line.
rock_vertices, rock_faces, snow_faces = [], [], []
for row in range(8):
    for col in range(49):
        x = -72 + col*3
        crest = 18 + 5*math.sin(x*.17) + 2.4*math.cos(x*.46)
        profile = (0,.18,.39,.66,.85,1,.69,.15)[row]
        z = -29 - row*3.6 + rnd.uniform(-1.0,1.0)
        y = 2 + crest*profile + rnd.uniform(-1.2,1.2)
        rock_vertices.append(xyz((x,y,z)))
        if row and col:
            k = row*49+col
            for tri in [(k-50,k-49,k),(k-50,k,k-1)]:
                mean = sum(rock_vertices[n][2] for n in tri)/3
                (snow_faces if mean > 18 + 1.4*math.sin(x*.43) else rock_faces).append(tri)
for name, faces, mat in [("Ridgeline",rock_faces,"alpine"),("Snowfields",snow_faces,"paper")]:
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(rock_vertices,[],faces)
    obj = bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    finish(obj,name,mat)
for x,z in [(-11,14),(11,11),(-13,-3),(12,-7)]:
    y=altitude(z)
    cylinder("Birch trunk",(x,y+1.25,z),.13,2.5,"paper")
    for dx,dz,h in [(-.55,.18,2.6),(.6,.20,2.8),(.05,-.2,3.55)]:
        ell("Birch leaves",(x+dx,y+h,z+dz),(1.2,1.1,1.1),"leaf")
# Open-front buildings with cutaway roofs for the third-person camera.
for x,z,greenhouse in [(-7,1,True),(7,-2,False)]:
    frame="metal" if greenhouse else "wood"
    wall="glass" if greenhouse else "oak"
    box("Floor",(x,.035,z),(5,.07,5), "paving",True)
    box("Back",(x,1.1,z-2.45),(5,2.2,.12),wall,True)
    for dx in (-2.45,2.45):
        box("Low side",(x+dx,.48,z),(.12,.96,5),wall,True)
        for dz in (-2.45,0,2.45):
            box("Upright",(x+dx,1.3,z+dz),(.13,2.6,.13),frame)
        box("Eave",(x+dx,2.6,z),(.16,.14,5.1),frame)
    for dz in (-2.45,0,2.45):
        pipe("Rafters",[(x-2.5,2.6,z+dz),(x,3.55,z+dz),(x+2.5,2.6,z+dz)],.08,frame)
    box("Rear canopy",(x,2.76,z-1.6),(5.15,.12,1.75),wall)
    box("Lintel",(x,2.42,z+2.45),(4.9,.45,.16),"paper")
for x,z in [(-8,.2),(-6,-.3),(-7,8),(7,8),(-8,13),(8,12)]:
    box("Raised bed",(x,.22,z),(1.6,.44,1.2),"oak",True)
    for i in range(14):
        px=x+rnd.uniform(-.68,.68);pz=z+rnd.uniform(-.48,.48)
        cylinder("Stem",(px,.63,pz),.023,.42,"green")
        ell("Bloom",(px,.85+rnd.uniform(-.03,.05),pz),(.105,.085,.105),rnd.choice(("pink","yellow","blossom")))
cylinder("Brass bell",(7,1.85,-2),.23,.32,"yellow",.085)
pipe("Bell cord",[(7,1.65,-2),(7,1.1,-2)],.014,"oak")
pipe("Bell bracket",[(7,2.04,-2),(7,2.04,-4.42)],.045,"metal")
cylinder("Watering can",(-7,.29,.55),.18,.44,"blue")
pipe("Spout",[(-7,.25,.55),(-6.62,.50,.55)],.055,"blue")
bench(7,-2.5)
bench(-5,12)
# Level platform on the crest, open from the trail.
box("Deck",(2,5.06,-24),(7,.12,3),"oak",True)
for x in (-1.3,.8,3,5.3):
    box("Post",(x,5.58,-25.4),(.12,1,.12),"wood")
box("Rail",(2,6,-25.4),(6.9,.12,.12),"wood",True)
for x in (-22,22):
    for z in range(-27,22,2):
        box("Hedge",(x,altitude(z)+.55,z),(.6,1.3,2.05),"needles",True)
for z in (-28,22): box("Boundary",(0,altitude(z)+.5,z),(44,1,.22),"wood",True)
def sign(text,x,y,z):
    return {"text":text,"position":[x,y,z],"size":.005}
save("alpine_park",[sign("SERRE BOTANIQUE",-7,2.43,3.56),sign("REFUGE DES PINS",7,2.43,.56),sign("BELVÉDÈRE",2,6.12,-25.25)],
     {"spawn":[0,.1,14],"park_return":[0,0,17],"water_bed":[-7,0,1.8],"refuge_bell":[7,0,-1],"overlook":[2,5.15,-23.7]})
manifest=out/"manifest.json"
data=json.loads(manifest.read_text())
data["zones"].update(zones)
manifest.write_text(json.dumps(data,ensure_ascii=False,indent=2)+"\n")
