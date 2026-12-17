extends Node2D
## NPCs keep their own dialogue and interaction targets, sharing Caramiel's atlas.
const FRAMES = preload("res://assets/art/character/walk.tres")
var character: Dictionary = {}
var walk_cycle := -1.0
var _attention := 0.0:
	set(value):
		_attention = value
		queue_redraw()
var _attentive := false
var _look := Vector2.ZERO
var _target_look := Vector2.ZERO
var _gesture: Tween

func configure(spec: Dictionary) -> void:
	character = spec.duplicate(true)
	queue_redraw()

func _draw() -> void:
	draw_character(self, character, _attention, _look, walk_cycle)

func set_attention(value: bool) -> void:
	if _attentive == value: return
	_attentive = value
	if is_instance_valid(_gesture): _gesture.kill()
	var settings := get_node_or_null("/root/SettingsService") if is_inside_tree() else null
	if not is_inside_tree() or (settings != null and settings.current.get("reduce_motion", false)):
		_attention = 1.0 if value else 0.0
		return
	_gesture = create_tween().set_trans(Tween.TRANS_CUBIC).set_ease(Tween.EASE_OUT)
	_gesture.tween_property(self, "_attention", 1.0 if value else 0.0, .16)

func look_toward(direction: Vector2) -> void:
	_target_look = direction.normalized()
	var settings := get_node_or_null("/root/SettingsService")
	if settings != null and settings.current.get("reduce_motion", false):
		_look = _target_look
		set_process(false)
		queue_redraw()
	else:
		set_process(_look.distance_squared_to(_target_look) > .0001)

func _process(delta: float) -> void:
	_look = _look.lerp(_target_look, 1.0 - exp(-16.0 * delta))
	if _look.distance_squared_to(_target_look) < .0001:
		_look = _target_look
		set_process(false)
	queue_redraw()

func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	set_process(false)

func _exit_tree() -> void:
	if is_instance_valid(_gesture): _gesture.kill()

static func draw_character(canvas: CanvasItem, _spec: Dictionary, attention := 0.0, look := Vector2.ZERO, walk := -1.0) -> void:
	var direction := "down"
	if walk >= 0.0:
		direction = "right"
	elif absf(look.x) > maxf(.5, absf(look.y)):
		direction = "left" if look.x < 0 else "right"
	elif look.y < -.5:
		direction = "up"
	var frame := int(walk * .5) % 4 if walk >= 0 else 0
	var art := FRAMES.get_frame_texture(direction, frame)
	canvas.draw_texture_rect(art, Rect2(-32, -62 - attention * 2, 64, 64), false)
