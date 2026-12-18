extends SceneTree
## Optional offline export for the native Rust frontend. Use a blank Godot 4.6.3
## project, --script /path/to/menu_atlas.gd -- /path/to/rust-ciel/assets.
## No Console CIEL project, system font or user profile is loaded.

class Sheet extends Node2D:
	const EXTRA = "ŒœŸ’←→↑↓"
	const SIZES = [16, 18, 24]
	const CELL = 36
	const ROWS = 9
	var widths := PackedStringArray()

	func _draw() -> void:
		var font := ThemeDB.fallback_font
		widths.clear()
		for i in SIZES.size():
			var size: int = SIZES[i]
			var baseline := roundi((CELL + font.get_ascent(size) - font.get_descent(size)) / 2)
			for index in 256 + EXTRA.length():
				if index < 32 or (index >= 127 and index < 160):
					widths.append("0")
					continue
				var ch := String.chr(index) if index < 256 else EXTRA[index - 256]
				var x := (index % 32) * CELL
				var y := (i * ROWS + index / 32) * CELL
				var advance := roundi(font.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x)
				widths.append(str(advance))
				draw_string(font, Vector2(x + 4, y + baseline), ch, HORIZONTAL_ALIGNMENT_LEFT, -1, size)
		# Scalable Brume panels. Leave a margin for the shadow on all sides.
		var colors := ["ffffff", "fbfcfd", "527fa3", "eef5fa", "ffefea"]
		var borders := ["d5dfe6", "cedae3", "416f94", "527fa3", "e6cdc5"]
		for i in colors.size():
			var panel := StyleBoxFlat.new()
			panel.bg_color = Color(colors[i])
			panel.border_color = Color(borders[i])
			panel.set_border_width_all(3 if i == 3 else 1)
			panel.set_corner_radius_all(16 if i == 0 else 12)
			panel.shadow_size = 6 if i == 0 else 2
			panel.shadow_color = Color(0.08, 0.14, 0.19, 0.12)
			panel.shadow_offset = Vector2(0, 2)
			draw_style_box(panel, Rect2(8 + i * 72, 980, 56, 56))

func _initialize() -> void:
	export_menu.call_deferred()

func export_menu() -> void:
	var out := OS.get_cmdline_user_args()[0]
	var view := SubViewport.new()
	view.size = Vector2i(1152, 1044)
	view.transparent_bg = true
	view.render_target_update_mode = SubViewport.UPDATE_ONCE
	view.disable_3d = true
	root.add_child(view)
	var sheet := Sheet.new()
	view.add_child(sheet)
	await RenderingServer.frame_post_draw
	var image := view.get_texture().get_image()
	for y in image.get_height():
		for x in image.get_width():
			var c := image.get_pixel(x, y)
			if c.a > 0.0 and c.a < 1.0:
				image.set_pixel(x, y, Color(c.r/c.a, c.g/c.a, c.b/c.a, c.a))
	assert(image.save_png(out.path_join("menu.png")) == OK)
	var file := FileAccess.open(out.path_join("advances.txt"), FileAccess.WRITE)
	file.store_line(" ".join(sheet.widths))
	quit()
