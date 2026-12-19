"""Blender 4.3: blender -b -t 4 --python tools/ateliers.py -- assets/ateliers
Original CC0 scene geometry. Coordinates measured in exported pixels, Y down.
The atlas keeps every part at its intended screen size, including the notch.
"""
import bpy as b, math, sys
from pathlib import Path
out=Path(sys.argv[-1]).resolve()
out.mkdir(parents=True,exist_ok=True)
b.context.preferences.filepaths.save_version=0
ink='19283b'; steel='415471'; light='bdcfdb'; pearl='e9eff3'; dark='101929'
gold='ffbe57'; coral='f58358'; jade='3dd6b6'; teal='167976'; wood='b57c58'; blue='5372bb'
def setup(w,h):
    global s, materials, group
    b.ops.wm.read_factory_settings(use_empty=True)
    b.context.preferences.filepaths.save_version=0
    s=b.context.scene; materials={}
    group=s.collection
    s.render.engine='CYCLES';s.cycles.samples=20;s.cycles.max_bounces=2
    s.cycles.use_denoising=False
    s.render.film_transparent=True
    s.render.resolution_x=w;s.render.resolution_y=h;s.render.resolution_percentage=100
    s.render.image_settings.file_format='PNG';s.render.image_settings.color_mode='RGBA'
    s.view_settings.view_transform='Standard'
    s.world=b.data.worlds.new('Studio');s.world.color=(0.52,0.56,0.63)
    b.ops.object.camera_add(location=(w/200,-h/200,23))
    s.camera=b.context.object;s.camera.data.type='ORTHO';s.camera.data.ortho_scale=w/100
    for x,y,z,p,size in [(w*.23,h*.06,7,525,4.0),(w*.91,h*.82,6,205,5)]:
        b.ops.object.light_add(type='AREA',location=(x/100,-y/100,z))
        l=b.context.object;l.data.energy=p;l.data.shape='DISK';l.data.size=size
def collection(name):
    global group
    group=b.data.collections.new(name)
    s.collection.children.link(group)
def paint(o,c):
    if c not in materials:
        m=b.data.materials.new(c)
        m.diffuse_color=tuple(((int(c[i:i+2],16)/255+.055)/1.055)**2.4 for i in (0,2,4))+(1,)
        m.roughness=.55;materials[c]=m
    o.data.materials.append(materials[c])
def part(o,c,z,name):
    o.name=name;paint(o,c)
    group.objects.link(o);s.collection.objects.unlink(o)
    if z:
        bevel=o.modifiers.new('Chanfrein','BEVEL');bevel.width=z/100;bevel.segments=3
def box(x,y,w,h,z,t,c,bevel=1,name="Pièce",angle=0):
    # A local mesh keeps the editable bevel in world units.
    mesh=b.data.meshes.new(name)
    mesh.from_pydata([(i*w/200,j*h/200,k*t/200) for k in (-1,1) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]],[],
        [(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)])
    mesh.update()
    o=b.data.objects.new(name,mesh);s.collection.objects.link(o)
    o.location=((x+w/2)/100,-(y+h/2)/100,(z+t/2)/100);o.rotation_euler.z=angle
    part(o,c,min(bevel,t*.45,w*.45,h*.45),name)
def disc(x,y,r,z,t,c,name="Rivet"):
    b.ops.mesh.primitive_cylinder_add(vertices=40,radius=r/100,depth=t/100,location=(x/100,-y/100,(z+t/2)/100))
    part(b.context.object,c,min(r*.16,t*.3),name)
def label(x,y,z,txt,size,c):
    b.ops.object.text_add(location=(x/100,-y/100,z/100))
    o=b.context.object;o.data.body=txt;o.data.align_x='CENTER';o.data.align_y='CENTER';o.data.size=size/100;o.data.extrude=.002
    part(o,c,0,txt)
def save(name):
    s.render.filepath='//'+name+'.png'
    b.ops.wm.save_as_mainfile(filepath=str(out/(name+'.blend')),compress=True)
    b.ops.render.render(write_still=True)
def screw(x,y,z):
    disc(x,y,4,z,2,light);box(x-2.8,y-.7,5.6,1.4,z+2,1,dark,0,angle=.7)
def tower():
    setup(1024,680)
    collection('01 · Établi et tapis antistatique')
    for i in range(8):
        box(0,i*39,800,39,-6,6,['9c664d','a67051','a56e50'][i%3],.65,'Chêne')
    box(529,7,261,138,0,5,'1c5d66',2,'Tapis antistatique')
    for i in range(13):box(539+i*20,13,1,126,5,.25,'33717a',0)
    for i in range(7):box(537,13+i*20,246,1,5,.25,'33717a',0)
    collection('02 · Châssis de tour ATX')
    box(58,12,458,288,0,13,ink,6,'Cadre')
    box(66,20,442,270,13,4,steel,2)
    box(69,225,436,63,17,7,ink,3,'Compartiment')
    box(57,238,47,38,24,4,dark,2,'Prise IEC')
    for i in range(3):box(67+11*i,255-7*(i%2),5,12,28,2,light)
    for i in range(12):box(324+10*i,238,5,39,24,2,dark)
    disc(478,258,20,24,3,light);disc(478,258,16,27,3,steel);label(478,258,31,"ON",13,pearl)
    box(118,235,194,44,24,3,dark,1,'Baie SSD')
    for i in range(12):box(131+i*3,263,2,10,27,1,gold)
    collection('03 · Carte mère et refroidissement')
    box(76,28,419,193,17,6,'166065',2,'PCB')
    for i in range(8):
        box(88,36+i*3,280-i*13,1,23,1,'409393',0,'Piste')
        box(220+i*28,132,22,10,23,4,ink,1,'Contrôleur')
        for a in range(5):box(222+i*28+4*a,128,2,4,23,1,light,0,'Broche')
    for x in [85,486]:
        for y in [37,211]:screw(x,y,23)
    box(87,53,112,112,24,8,dark,4,'Radiateur')
    disc(143,109,53,32,3,steel);disc(143,109,47,35,3,dark)
    for i in range(11):
        a=i*math.tau/11
        box(143+29*math.cos(a)-15,109-29*math.sin(a)-7,30,14,38,5,'728ead',2,'Pale',a+.44)
    disc(143,109,16,43,4,ink);disc(143,109,8,47,1,jade)
    for i in range(7):
        disc(98+15*i,188,6,23,7,ink);disc(98+15*i,188,4.5,30,2,light)
    for y,name in [(94,'A2'),(178,'B2')]:
        box(246,y-21,208,42,24,5,dark,2,'Support '+name)
        box(253,y-6,194,13,29,3,steel)
        for i in range(38):box(257+i*5,y-3,2,6,32,1,gold,0,'Contact')
        box(317,y-17,9,34,32,2,coral,0,'Détrompeur')
        label(269,y-31,27,name,16,pearl)
    collection('04 · Emballage et couvercle')
    box(529,154,261,148,0,6,'e19949',2,'Boîte du kit')
    for y in [174,233]:box(546,y,227,51,6,3,ink,1,'Mousse')
    box(487,326,256,144,0,9,'eeb65d',4,'Opercule')
    box(491,330,248,136,9,3,'263b57',1)
    box(491,330,13,136,12,1,coral)
    label(620,367,14,'KIT  /  DDR4',26,pearl);label(620,400,14,'2 × 8 Go',21,gold)
    for i in range(19):box(536+9*i,431,3+i%3,14,12,1,light,0)
    collection('05 · Panneau latéral')
    box(3,325,454,282,0,12,'3c5169',5,'Tôle amovible')
    box(14,337,432,258,12,4,'304359',1)
    for row in range(9):
        for j in range(10):box(45+j*21,379+row*13,15,7,16,2,dark)
    for x in [18,442]:
        for y in [339,591]:screw(x,y,16)
    box(302,361,115,40,16,3,ink);label(359,381,20,'CIEL / 04',18,pearl)
    for i in range(3):box(307+i*21,515,10,52,16,2,jade,angle=-.4)
    collection('06 · DIMM anciennes et neuves')
    for x,c in [(490,'67768d'),(700,'17a787')]:
        y=493
        box(x,y,196,27,0,4,c,1,'Barrette')
        for i in range(8):
            box(x+5+i*24,y+3,18,18,4,2,ink,.5,'Puce mémoire')
        for i in range(39):
            if i not in (13,14):box(x+i*5,y+27,4,7,0,1,gold,0,'Contact')
        box(x+66,y+20,8,7,4,1,coral,0,'Encoche')
        box(x+151,y+6,32,11,7,1,pearl,0,'Repère')
    collection('07 · Loquets, fiche secteur et disques')
    for x,c in [(495,jade),(551,coral)]:
        box(x,548,39,38,0,6,ink,2,'Charnière')
        box(x+5,553,29,28,6,5,c,2,'Poussoir')
        box(x+10,559 if x==495 else 570,19,4,11,1,ink,0)
    box(612,554,41,13,0,5,ink);box(650,543,47,36,0,10,dark,4,'Cordon')
    for i in range(4):box(656+7*i,547,3,28,10,2,steel)
    for x,c in [(493,steel),(700,blue)]:
        box(x,609,182,40,0,5,c,2,'SSD SATA')
        label(x+84,629,6,'SSD   /   '+('256 Go' if x==493 else '1 To'),17,pearl)
        for y in [617,641]:screw(x+171,y,5)
    save('tour')
tower()
def studio():
    setup(1400,920)
    collection('Maison · sol et murs')
    for row in range(19):
        for j in range(6):
            x=240*j-(90 if row%2 else 0)
            box(x,row*49,240,49,-6,6,['d1a882','d8b290','cfaa87'][(row+2*j)%3],1,'Parquet')
    for wall in [(40,40,1320,24),(40,856,1320,24),(40,64,24,792),(1336,64,24,792)]:box(*wall,0,45,pearl,4,'Mur')
    for x in [220,926]:
        box(x,48,270,66,2,47,steel)
        for i in range(3):box(x+i*88+4,54,84,54,49,2,'b4e2eb')
    box(582,850,236,33,45,6,teal);label(700,804,9,'SORTIE',27,ink)
    box(368,192,644,555,0,3,'b46147',1,'Tapis')
    box(379,203,622,533,3,2,'f4c17f')
    box(386,210,608,519,5,2,'be694f')
    collection('Studio · poste de la créatrice')
    for x in [220,820]:
        box(x,232,364,214,11,38,'78553e',8,'Bureau')
        box(x-3,230,370,210,49,10,'e5c4a0',4,'Plateau')
        box(x+31,253,299,155,59,2,'405569')
        box(x+73,254,214,62,62,10,ink)
        box(x+163,226,32,55,72,30,steel)
        box(x+45,173,274,143,100,14,ink,6,'Moniteur')
        box(x+54,181,256,123,114,2,'152837' if x==220 else 'fff8e4')
        if x==220:
            label(x+182,239,117,'<h3>Bienvenue</h3>',22,jade)
            for i,c in enumerate([blue,coral,jade]):box(x+85,260+i*10,66+i*29,4,117,1,c)
        else:
            label(x+182,222,117,'MON STUDIO',26,teal)
            box(x+99,254,164,29,116,2,coral)
            label(x+182,269,119,'Mes projets',16,ink)
        box(x+71,340,173,54,62,5,dark,2,'Clavier')
        for r in range(4):
            for i in range(13):box(x+75+i*13,344+r*12,11,9,67,2,light)
        box(x+258,346,26,38,62,12,pearl,6,'Souris')
        disc(x+23,330,16,59,13,pearl);disc(x+23,330,12,72,1,'4c2b21')
    collection('Studio · plantes et affiches')
    for x in [130,1270]:
        for y in [170,755]:
            disc(x,y,48,0,34,'cc734f');disc(x,y,39,34,2,wood)
            for i in range(9):
                a=i*math.tau/9
                box(x+30*math.cos(a)-35,y-30*math.sin(a)-12,70,24,36+i*3,5,['226754','368969','5bae73'][i%3],2,'Feuille',a)
    label(700,158,20,'STUDIO WEB',36,ink)
    save('studio')
def facade():
    setup(400,312)
    collection('Maison web · façade')
    box(22,70,356,232,0,12,'f1dab9',5,'Enduit')
    box(14,289,372,16,11,7,steel)
    box(12,21,376,78,11,18,teal,7,'Toiture')
    for i in range(20):box(20+i*18,23,4,73,29,2,'39928a')
    box(284,6,43,54,34,9,'ae5c49',2,'Cheminée')
    box(24,103,352,55,13,6,ink)
    label(200,130,21,'< STUDIO WEB />',32,pearl)
    for x in [39,263]:
        box(x,177,98,84,12,6,ink)
        for i in [0,1]:box(x+6+45*i,182,41,71,18,2,'80b9cd')
        box(x-4,252,106,14,21,12,coral)
        for i in range(7):disc(x+i*14+7,251-(i%3)*5,10,33,5,'46875d')
    box(151,168,98,138,20,6,dark)
    box(157,171,86,129,26,4,'3f6778')
    box(164,178,72,65,30,3,'88b9c9')
    disc(227,259,5,30,4,gold)
    save('facade')
studio()
facade()
