"""Rebuild the school bus shelter with blender -b --python tools/build_school_shelter.py."""
from pathlib import Path
import bpy
from mathutils import Vector

output = Path(__file__).resolve().parents[1] / "assets/campus3d"
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete()
def beam(name, location, size, rgb):
    bpy.ops.mesh.primitive_cube_add(size=1, location=location)
    obj = bpy.context.object
    obj.name = name
    obj.dimensions = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    mat = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    mat.diffuse_color = (*rgb, 1)
    obj.data.materials.append(mat)
    bevel = obj.modifiers.new("Rounded edges", "BEVEL")
    bevel.width = .023
    bevel.segments = 2
    obj.modifiers.new("Normals", "WEIGHTED_NORMAL")

metal = (.10,.19,.23)
for x in (-1.6,1.6):
    beam("Upright",(x,.38,1.12),(.1,.12,2.24),metal)
    beam("Seat bracket",(x*.78,.1,.24),(.08,.38,.48),metal)
for y in (-.13,.025,.18):
    beam("Oak slat",(0,y,.49),(2.85,.14,.08),(.54,.32,.16))
beam("Wind screen",(0,.4,1.32),(3.1,.04,1.35),(.46,.67,.72))
beam("Timetable",(.96,.35,1.43),(.52,.05,.68),(.92,.9,.81))
for i in range(5):
    beam("Timetable lines",(.96,.316,1.65-i*.10),(.38,.015,.025),metal)
beam("Canopy",(0,0,2.32),(3.58,1.44,.12),metal)
beam("Route stripe",(0,-.725,2.32),(3.5,.018,.065),(.98,.65,.14))
bpy.ops.export_scene.gltf(filepath=str(output/"school_bus_shelter.glb"),export_apply=True)
scene=bpy.context.scene
scene.render.engine='CYCLES'
scene.cycles.samples=10
scene.cycles.use_denoising=False
scene.render.film_transparent=True
scene.render.resolution_x=480
scene.render.resolution_y=360
scene.render.resolution_percentage=100
for pos,power in [((-3,-4,6),650),((4,-1,5),350)]:
    bpy.ops.object.light_add(type='AREA',location=pos)
    lamp=bpy.context.object
    lamp.data.energy=power
    lamp.data.size=4
    lamp.rotation_euler=(Vector((0,0,1))-lamp.location).to_track_quat('-Z','Y').to_euler()
bpy.ops.object.camera_add(location=(.4,-7,4.2))
camera=bpy.context.object
camera.rotation_euler=(Vector((0,0,1.25))-camera.location).to_track_quat('-Z','Y').to_euler()
camera.data.type='ORTHO'
camera.data.ortho_scale=3.92
scene.camera=camera
scene.render.filepath=str(output/"school_bus_shelter.png")
bpy.ops.render.render(write_still=True)
