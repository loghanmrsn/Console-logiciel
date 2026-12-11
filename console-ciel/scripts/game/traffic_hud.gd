extends PanelContainer
## A native HUD stays readable while the camera follows the crossing.
var world: Node2D
var _status: Label
var _last_seconds := -1
var _last_green := false

func _ready() -> void:
	name = "traffic_hud"
	theme_type_variation = "HUDPanel"
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	position = Vector2(12, 64)
	custom_minimum_size.x = 245
	var column := VBoxContainer.new()
	add_child(column)
	_status = Label.new()
	_status.name = "pedestrian_signal"
	_status.add_theme_font_size_override("font_size", 18)
	column.add_child(_status)
	var detail := Label.new()
	detail.text = "Centre : rouge = 200 points\nChoc : retour sur le trottoir"
	detail.add_theme_font_size_override("font_size", 13)
	column.add_child(detail)

	if get_parent() is Control:
		get_parent().resized.connect(_fit)
	get_viewport().size_changed.connect(_fit)
	_fit()

func _fit() -> void:
	var compact := get_viewport_rect().size.x<1000
	custom_minimum_size.x=210 if compact else 245
	var font_size := 15 if compact else 18
	if _status.get_theme_font_size("font_size") != font_size: _status.add_theme_font_size_override("font_size",font_size)
	if get_parent() is Control: position=Vector2(maxf(12,(get_parent().size.x-custom_minimum_size.x)*.5),12)

func _process(_delta: float) -> void:
	visible = is_instance_valid(world) and is_instance_valid(world.traffic) and world.traffic.enabled and world.is_visible_in_tree() and world.get_player_position().distance_squared_to(Vector2(900,700)) < 650.0 * 650.0
	if not visible: return
	var green: bool = world.traffic.phase == world.traffic.Phase.GREEN
	var seconds := maxi(0, ceili(world.traffic.remaining))
	if seconds == _last_seconds and green == _last_green: return
	_last_seconds = seconds
	_last_green = green
	_status.text = ("✓ VERT · Traversez" if green else "● ROUGE · Attendez") + (" · %ds" % seconds if seconds > 0 else "")
	reset_size()
