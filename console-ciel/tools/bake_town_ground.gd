extends SceneTree
## Capture the authored ground layers with Godot Compatibility. Moving actors,
## y-sorted furniture and interactive objects are separate runtime nodes.
const Town = preload("res://scripts/game/town_layout.gd")
const OUTPUT := "res://assets/art/town_ground/courtyard.png"

func _initialize() -> void:
	_bake.call_deferred()

func _bake() -> void:
	var view := SubViewport.new()
	view.disable_3d = true
	view.size = Vector2i((Town.SIZE / 3.0).ceil())
	view.size_2d_override = Vector2i(Town.SIZE)
	view.size_2d_override_stretch = true
	view.render_target_update_mode = SubViewport.UPDATE_ONCE
	var ground = load("res://scripts/game/campus_visual.gd").new()
	ground.add_child(load("res://scripts/game/town_visual.gd").new())
	view.add_child(ground)
	root.add_child(view)
	await RenderingServer.frame_post_draw
	var pixels := view.get_texture().get_image()
	pixels.convert(Image.FORMAT_RGB8)
	var result := pixels.save_png(OUTPUT)
	view.free()
	quit(result)
