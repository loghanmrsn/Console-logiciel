extends SceneTree
## The 12 poses share a single transparent atlas. Bake once in Compatibility.
const CELL := Vector2i(128, 144)
const DIRECTIONS := ["down", "up", "left", "right"]
const ATLAS := "res://assets/art/character/walk.png"

class Walker extends Node2D:
	const INK := Color("21314a")
	const SKIN := Color("f4b480")
	const BLUE := Color("2388df")
	const CAP := Color("ffbf43")

	func pill(a: Vector2, b: Vector2, width: float, color: Color) -> void:
		draw_line(a, b, color, width, true)
		draw_circle(a, width / 2, color, true, -1, true)
		draw_circle(b, width / 2, color, true, -1, true)

	func pose(direction: String, step: int) -> void:
		var side := direction in ["left", "right"]
		var back := direction == "up"
		var lift := absf(step)
		var head := Vector2(32, 22 - lift)
		draw_set_transform(Vector2(32,65), 0, Vector2(1,0.22))
		draw_circle(Vector2.ZERO, 19, Color(0.08,0.12,0.17,0.24))
		draw_set_transform(Vector2.ZERO)
		for foot in [-1,1]:
			var stride: int = step * foot
			var x: float = 32.0 + (stride * 9.0 if side else foot * 6.0)
			var y := 62.0 - (4 if stride < 0 else 0)
			pill(Vector2(32 + foot * 4,48), Vector2(x,y), 10, INK)
			pill(Vector2(x-2,y+1), Vector2(x+4,y+1), 6, Color("fff7e6"))
		if not side:
			for arm in [-1,1]:
				var wrist := Vector2(32 + arm * 14,48 + arm * step * 3)
				pill(Vector2(32 + arm * 8,37-lift),wrist,9,Color("1765b1"))
				draw_circle(wrist,4,SKIN)
		pill(Vector2(32,37-lift),Vector2(32,45-lift),23,BLUE)
		if side:
			pill(Vector2(23,37),Vector2(23,48),11,INK)
			var hand := Vector2(34 - step * 8,49-lift)
			pill(Vector2(34,37-lift),hand,9,Color("155ca3"))
			draw_circle(hand,4,SKIN)
		elif back:
			pill(Vector2(32,40),Vector2(32,47),17,INK)
		else:
			draw_colored_polygon(PackedVector2Array([Vector2(26,35),Vector2(32,42),Vector2(38,35)]),Color("fff3db"))
		draw_circle(head,16,INK,true,-1,true)
		if not back:
			var face := head + Vector2(5 if side else 0,3)
			draw_circle(face,13,SKIN,true,-1,true)
			if not side: draw_circle(face + Vector2(-5,0),2.1,INK)
			draw_circle(face + Vector2(6,0),2.1,INK)
			if not side: draw_arc(face+Vector2(0,3),4,.45,PI-.45,10,INK,1.6,true)
		draw_circle(head-Vector2(0,10),11,CAP,true,-1,true)
		pill(head+Vector2(-12,-5),head+Vector2(20 if side else 12,-5),6,Color("e6882c"))
		if not back: draw_circle(head+Vector2(6 if side else 0,-11),3,Color("fff7e6"))

	var direction: String
	var step: int
	func _draw() -> void:
		pose(direction,step)

func _initialize() -> void:
	_bake.call_deferred()

func _bake() -> void:
	var view := SubViewport.new()
	view.size = CELL * Vector2i(3,4)
	view.transparent_bg = true
	view.disable_3d = true
	view.render_target_update_mode = SubViewport.UPDATE_ONCE
	for row in DIRECTIONS.size():
		for column in 3:
			var walker := Walker.new()
			walker.direction = DIRECTIONS[row]
			walker.step = [0,1,-1][column]
			walker.position = Vector2(CELL * Vector2i(column,row))
			walker.scale = Vector2(2,2)
			if walker.direction == "left":
				walker.position.x += CELL.x
				walker.scale.x = -2
			view.add_child(walker)
	root.add_child(view)
	await RenderingServer.frame_post_draw
	var sheet := view.get_texture().get_image()
	sheet.convert(Image.FORMAT_RGBA8)
	sheet.fix_alpha_edges()
	var result := sheet.save_png(ATLAS)
	view.free()
	quit(result)
