extends Control
const FRAMES = preload("res://assets/art/character/walk.tres")

var frame = 'frame_default'
var frame_spec: Dictionary={}

func _init() -> void:
	custom_minimum_size = Vector2(62, 62)
	mouse_filter = Control.MOUSE_FILTER_IGNORE

	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST

func _draw() -> void:
	var center := size / 2
	var r := minf(size.x, size.y) * .42
	draw_circle(center, r, Color("f6ecd9"))
	var extent := roundf(r * 1.94)
	draw_texture_rect(FRAMES.get_frame_texture("down", 0), Rect2((center - Vector2.ONE * extent / 2).round(), Vector2.ONE * extent), false)
	var outline=Color(frame_spec.get('color','#A6B7C4'))
	var width=minf(float(frame_spec.get('width',2))*size.x/62.0,r*.20)
	var kind=frame_spec.get('style','double' if 'double' in frame else 'simple')
	draw_arc(center,r+(r*.05 if kind=='round' else 0),0,TAU,64,outline,maxf(1,width),true)
	if kind=='double':
		draw_arc(center,r+r*.14,0,TAU,64,outline,maxf(1,width*.45),true)
