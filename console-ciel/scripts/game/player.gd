extends CharacterBody2D
## Physics keeps the feet solid; interpolation smooths the rendered character.
const SPEED := 260.0
const SPRINT_MULTIPLIER := 1.10
const ACCELERATION := 2400.0
var controls_enabled := true
var reserve_map_arrow := false
var facing := Vector2.DOWN
var avatar3d: Control
var sprite: AnimatedSprite2D
var _direction := "down"

func _ready() -> void:
	collision_layer = 2
	collision_mask = 1
	var collider := CollisionShape2D.new()
	var circle := CircleShape2D.new()
	circle.radius = 10.0
	collider.shape = circle
	add_child(collider)
	sprite = AnimatedSprite2D.new()
	sprite.name = "CharacterAnimation"
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	sprite.sprite_frames = preload("res://assets/art/character/walk.tres")
	add_child(sprite)
	set_visual_scale(1.0)
	_update_animation(false)

func set_visual_scale(multiplier: float) -> void:
	# Feet stay anchored to the same collision body; this changes only the art.
	var width := sprite.sprite_frames.get_frame_texture("down", 0).get_width()
	sprite.scale = Vector2.ONE * (64.0 / width) * multiplier
	sprite.position = Vector2(0, -30) * multiplier

func _physics_process(delta: float) -> void:
	var router := get_node_or_null("/root/SceneRouter")
	if not controls_enabled or not is_visible_in_tree() or (router != null and not router.gameplay_allowed()):
		velocity = Vector2.ZERO
		_update_animation(false, true)
		return
	var direction := Input.get_vector("game_left", "game_walk_right" if reserve_map_arrow else "game_right", "game_up", "game_down")
	if direction.length_squared() > .001:
		facing = direction.normalized()
		# Keep the current axis near diagonals instead of flickering left/down
		# with tiny stick variations. A clear axis change still turns at once.
		var horizontal := absf(facing.x)
		var vertical := absf(facing.y)
		if horizontal > vertical + .12 or (_direction in ["left", "right"] and horizontal >= vertical - .12):
			_direction = "right" if facing.x > 0 else "left"
		else:
			_direction = "down" if facing.y > 0 else "up"
		velocity = velocity.move_toward(direction * SPEED * (SPRINT_MULTIPLIER if Input.is_action_pressed("game_sprint") else 1.0), ACCELERATION * delta)
	else:
		# Stop immediately on release; acceleration must never create drift.
		velocity = Vector2.ZERO
	move_and_slide()
	_update_animation(get_position_delta().length_squared() > .0001)

func _update_animation(walking: bool, frozen := false) -> void:
	var reduced := bool(SettingsService.current.get("reduce_motion", false))
	var clip := _direction if walking else "idle_" + _direction
	if sprite.animation != clip: sprite.animation = clip
	if reduced or frozen:
		if sprite.is_playing(): sprite.stop()
		return
	sprite.speed_scale = clampf(velocity.length() / SPEED, .35, SPRINT_MULTIPLIER) if walking else 1.0
	if not sprite.is_playing(): sprite.play()
