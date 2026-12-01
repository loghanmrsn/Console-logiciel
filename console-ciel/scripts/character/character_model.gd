extends Node3D
## One real skinned GLB; outfit meshes and materials are shared within this rig.
const Surfaces=preload("res://scripts/character/character_materials.gd")
const Catalog=preload("res://scripts/services/character_catalog.gd")
const BODIES={"classic":"res://assets/character3d/compact/classic.glb","human":"res://assets/character3d/compact/human.glb","rabbit":"res://assets/character3d/compact/rabbit.glb"}
var figure: Node3D
var animation: AnimationPlayer
var skeleton: Skeleton3D
var meshes: Array[MeshInstance3D]=[]
var _materials={}
var _appearance={}
var _sample_rotations: Array[Quaternion]=[]
var _sample_positions: Array[Vector3]=[]
var _bone_indices: Dictionary = {}
var _clips: Dictionary = {}
var _model_id: String = ""
var _world_shadows := false
func _ready() -> void:
	configure(_appearance if not _appearance.is_empty() else Catalog.defaults().appearance)
func _load_body(id: String) -> void:
	if figure!=null:
		remove_child(figure)
		figure.free()
	_bone_indices.clear()
	meshes.clear();_materials.clear();_clips.clear();_sample_rotations.clear();_sample_positions.clear()
	animation=null;skeleton=null;_model_id=id
	figure=load(BODIES[id]).instantiate()
	add_child(figure)
	animation=figure.find_child("AnimationPlayer",true,false)
	for node in figure.find_children("*","Skeleton3D",true,false): skeleton=node;break
	if animation!=null: animation.callback_mode_process=AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
	if animation != null:
		for clip in animation.get_animation_list():
			for state in ["walk", "idle"]:
				if state in clip: _clips[state] = clip
	for node in figure.find_children("*","MeshInstance3D",true,false): meshes.append(node)
func configure(a: Dictionary) -> void:
	a=Catalog.normalize_appearance(a)
	_appearance=a.duplicate()
	if not is_inside_tree(): return
	if figure==null or _model_id!=a.model:_load_body(a.model)
	var selected=["body","eyes_"+a.eyes,"smile_"+a.smile]
	for slot in Catalog.CATEGORIES:
		if slot=="hair" and a.model=="rabbit":continue
		if slot=="socks" and (a.trousers=="tights" or a.top=="madison"):continue
		if slot=="trousers" and a.top=="madison":
			selected.append("trousers_tights")
		else:selected.append(slot+"_"+a[slot])
	var colors={"skin":Catalog.SKIN[a.skin],"fur":Catalog.FUR[a.fur],"tail_fur":Catalog.FUR[a.fur],"hair":Catalog.HAIR_COLORS[a.hair_color],"eyes":Catalog.EYE_COLORS[a.eye_color],"lips":Catalog.LIPS[a.lips]}
	for slot in ["top","trousers","headwear","socks","shoes","accessory"]: colors["hat" if slot=="headwear" else slot]=Catalog.COLORS[a[slot+"_color"]]
	if a.top=="madison":colors.trousers=Catalog.COLORS.black
	for mesh in meshes:
		mesh.visible=String(mesh.name) in selected
		mesh.cast_shadow=GeometryInstance3D.SHADOW_CASTING_SETTING_ON if _world_shadows else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if not mesh.visible: continue
		for surface in mesh.mesh.get_surface_count():
			var original=mesh.mesh.surface_get_material(surface)
			if original==null: continue
			var name_=str(original.resource_name)
			if name_ not in colors: continue
			if not _materials.has(name_):
				_materials[name_]=original.duplicate() if name_ in ["eyes","tail_fur"] else ShaderMaterial.new()
			if name_ in ["eyes","tail_fur"]:
				_materials[name_].albedo_color=Color(str(colors[name_]))
				_materials[name_].roughness=.90 if name_=="tail_fur" else .26
				_materials[name_].metallic_specular=.45
			else:Surfaces.configure(_materials[name_],name_,Color(str(colors[name_])),a)
			mesh.set_surface_override_material(surface,_materials[name_])
	pose(false,0)
func pose(walking: bool, seconds: float) -> void:
	if animation==null: return
	var selected: String = _clips.get("walk" if walking else "idle", "")
	if selected.is_empty(): return
	# AnimationMixer can omit constant tracks. Always discard the preceding
	# procedural/seated pose before sampling, even at the exact same timestamp.
	if skeleton!=null:skeleton.reset_bone_poses()
	if animation.current_animation!=selected: animation.play(selected)
	animation.seek(fmod(seconds,animation.get_animation(selected).length) if walking else 0,true)
	animation.advance(0)
	_sample_rotations.clear();_sample_positions.clear()
	if skeleton!=null:
		for i in skeleton.get_bone_count():
			_sample_rotations.append(skeleton.get_bone_pose_rotation(i))
			_sample_positions.append(skeleton.get_bone_pose_position(i))
		if walking:
			var stride:=TAU * seconds / animation.get_animation(selected).length
			_sway("spine",Vector3(0,sin(stride)*.044,cos(stride)*.018))
			_sway("head",Vector3(cos(stride*2)*.012,-sin(stride)*.022,0))

func _sway(name_: String,angles: Vector3) -> void:
	if not _bone_indices.has(name_):
		var found=skeleton.find_bone(name_)
		if found<0: found=skeleton.find_bone(name_.replace("-1","_1"))
		_bone_indices[name_]=found
	var index: int=_bone_indices[name_]
	if index>=0 and index<_sample_rotations.size():skeleton.set_bone_pose_rotation(index,_sample_rotations[index]*Quaternion.from_euler(angles))
func sit() -> void:
	if skeleton==null:return
	for side in [-1,1]:
		_sway("thigh_"+str(side),Vector3(-1.25,0,0))
		_sway("shin_"+str(side),Vector3(1.15,0,0))
	var hips=skeleton.find_bone("hips")
	if hips>=0 and hips<_sample_positions.size():skeleton.set_bone_pose_position(hips,_sample_positions[hips]+Vector3(0,-.27,0))

func breathe(seconds: float) -> void:
	# Small, additive rest pose. Never rotate the actor or change its collision capsule.
	if skeleton == null: return
	_sway("spine", Vector3(sin(seconds * 1.8) * .009, 0, 0))
	_sway("head", Vector3(0, sin(seconds * .55) * .025, 0))

func enable_world_shadows() -> void:
	_world_shadows=true
	for mesh in meshes:
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
func visible_triangles() -> int:
	var total=0
	for mesh in meshes:
		if mesh.visible:
			for s in mesh.mesh.get_surface_count(): total+=mesh.mesh.surface_get_array_index_len(s)/3
	return total
