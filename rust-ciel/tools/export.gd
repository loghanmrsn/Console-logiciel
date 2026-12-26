extends SceneTree
## Offline asset extractor. Run against an isolated copy of the reference revision.
## All positions, collision shapes and draw calls come from the courtyard scene.
const ZOOM := 0.68
const WATER_FRAMES := 24
var out: String
var view: SubViewport

func _initialize() -> void:
	extract.call_deferred()

func snapshot() -> Image:
	view.render_target_update_mode = SubViewport.UPDATE_ONCE
	await RenderingServer.frame_post_draw
	return view.get_texture().get_image()

func store(image: Image, path: String) -> void:
	# The transparent viewport is premultiplied. Store straight RGBA for SDL.
	for y in image.get_height():
		for x in image.get_width():
			var c := image.get_pixel(x, y)
			if c.a > 0.0 and c.a < 1.0:
				image.set_pixel(x, y, Color(c.r/c.a, c.g/c.a, c.b/c.a, c.a))
	assert(image.save_png(out.path_join(path)) == OK)

func extract() -> void:
	out = OS.get_cmdline_user_args()[1]
	var world = load("res://scenes/investigation_world.tscn").instantiate()
	root.size = Vector2i(800, 480)
	root.add_child(world)
	world.restore_progress({"room_id":"courtyard", "checkpoint_id":"from_first", "completed_missions":["lighting","lock","computer"]})
	world.player.position = Vector2(2610, 1780)
	world.player.reset_physics_interpolation()
	world.set_controls_enabled(true)
	for tick in 8: await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(out.path_join("../godot-reference.png"))
	world.set_controls_enabled(false)
	world.hide()
	view = SubViewport.new()
	view.transparent_bg = true
	view.disable_3d = true
	view.size = Vector2i(1440, 900)
	view.render_target_update_mode = SubViewport.UPDATE_DISABLED
	root.add_child(view)
	var file := FileAccess.open(out.path_join("courtyard.txt"), FileAccess.WRITE)
	var anchor := Vector2(720,650)
	var index := 0
	for body in world._room_root.find_children("*", "StaticBody2D", true, false):
		if not body.name.begins_with("CampusWall"): continue
		var collider: CollisionShape2D = body.get_child(0)
		var center: Vector2 = body.position + collider.position
		var shape = collider.shape
		var half: Vector2 = Vector2(shape.radius, 0) if shape is CircleShape2D else shape.size * 0.5
		var spec := "%.1f %.1f %.1f %.1f %.1f" % [center.x,center.y,half.x,half.y,body.position.y]
		var art := "- 0 0"
		if body.get_child_count() > 1:
			var visual = body.get_child(1)
			var fountain: bool = visual == world.town_fountain
			visual.reparent(view, false)
			visual.position = anchor
			visual.scale = Vector2.ONE * ZOOM
			visual.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
			visual.set_process(false)
			var filename := "prop%03d" % index
			if fountain: filename = "water"
			var cropped: Rect2i
			var atlas: Image
			for i in (WATER_FRAMES if fountain else 1):
				if fountain: visual.water_time = i / 12.0
				visual.queue_redraw()
				var image := await snapshot()
				if i == 0:
					cropped = image.get_used_rect()
					if cropped.has_area():
						assert(Rect2i(Vector2i.ZERO,view.size).encloses(cropped.grow(1)))
						if fountain:
							cropped = cropped.grow(3)
							atlas = Image.create(cropped.size.x*6,cropped.size.y*4,false,Image.FORMAT_RGBA8)
						var offset := cropped.position - Vector2i(anchor)
						art = "%s %d %d" % [filename,offset.x,offset.y]
				if not cropped.has_area(): continue
				if fountain: atlas.blit_rect(image, cropped, Vector2i(i%6,i/6)*cropped.size)
				else: atlas = image.get_region(cropped)
			if atlas != null: store(atlas, filename+".png")
			visual.free()
		file.store_line(spec+" "+art)
		index+=1
	file.close()
	print("Courtyard bodies: ",index)
	await export_ui()
	quit()

func label(parent: Control, text: String, rect: Rect2, size: int, alignment := HORIZONTAL_ALIGNMENT_CENTER) -> void:
	var l := Label.new()
	l.text = text
	l.position = rect.position
	l.size = rect.size
	l.horizontal_alignment = alignment
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	l.add_theme_font_size_override("font_size",size)
	parent.add_child(l)

func export_ui() -> void:
	view.size = Vector2i(800,480)
	var theme = load("res://scripts/ui/theme_factory.gd").build({}, {})
	for name in ["game","menu"]:
		var ui := Control.new()
		ui.theme = theme
		ui.size = view.size
		view.add_child(ui)
		var avatar = load("res://scripts/ui/avatar_icon.gd").new()
		avatar.custom_minimum_size = Vector2(44,44)
		avatar.position = Vector2(13,5)
		avatar.size = Vector2(44,44)
		ui.add_child(avatar)
		label(ui,"Caramiel",Rect2(64,0,180,54),18,HORIZONTAL_ALIGNMENT_LEFT)
		label(ui,"Console CIEL",Rect2(560,0,220,54),20,HORIZONTAL_ALIGNMENT_RIGHT)
		var badge := PanelContainer.new()
		badge.theme_type_variation = "HUDPanel"
		badge.position = Vector2(26,68)
		ui.add_child(badge)
		var caption := Label.new()
		caption.text = "Place des Tilleuls"
		caption.add_theme_font_size_override("font_size",16)
		badge.add_child(caption)
		var help := "Flèches ou ZQSD · marcher     Maj · sprinter     Échap · pause"
		if name != "game":
			help = "←  →   Choisir                  Entrée   Valider"
		label(ui,help,Rect2(0,444,800,34),15)
		await process_frame
		store(await snapshot(),name+".png")
		ui.free()
	for title in ["Commencer","Reprendre","Quitter"]:
		for active in [false,true]:
			var button := Button.new()
			button.theme = theme
			button.text = title
			button.size = Vector2(218,48)
			button.position = Vector2(14,12)
			button.mouse_filter = Control.MOUSE_FILTER_IGNORE
			if active: button.theme_type_variation = "PrimaryButton"
			view.add_child(button)
			await process_frame
			var image := await snapshot()
			store(image.get_region(Rect2i(0,0,246,74)),title+str(int(active))+".png")
			button.free()
