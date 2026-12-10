extends "res://tests/school_ui_tests.gd"
## Run with a graphical Compatibility driver and -- --pi-2d.
func _run() -> void:
	await process_frame
	saves=root.get_node("SaveService")
	profiles=root.get_node("ProfileService")
	settings=root.get_node("SettingsService")
	state=root.get_node("AppState")
	investigation=root.get_node("InvestigationService")
	router=root.get_node("SceneRouter")
	controllers=root.get_node("ControllerService")
	controllers.debug_set_devices([0])
	test_root="user://tests/town_%s" % Time.get_ticks_usec()
	saves.root_path=test_root
	settings.storage_root=test_root
	state.clear_profile()
	captures="--screenshots" in OS.get_cmdline_user_args() and DisplayServer.get_name()!="headless"
	_check(profiles.use_dev_profile().ok,"Profil isolé")
	profile_id=state.profile.id
	var doc: Dictionary=state.profile.duplicate(true)
	doc.progress.room_id="courtyard"
	doc.progress.checkpoint_id="from_first"
	doc.wallet.points=100
	state.commit_profile(saves.write_profile(doc).data)
	app=load("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	await _frames(25)
	app._show_screen("home")
	await _frames(4)
	_check(root.get_node("PlatformService").lightweight, "Mode Pi 2D actif")
	_check(Engine.max_fps == 30, "Plafond de rendu à 30 images/s")
	_check(_find("home_character") == null and _find("home_campus_3d") == null and _find("home_alpine_park") == null, "Accueil 2D")
	await _activate("continue_game",true)
	var player = app.demo.world.player
	var start: Vector2 = player.position
	Engine.max_fps = 0
	OS.low_processor_usage_mode = false
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	for i in range(24):
		await process_frame
	var samples: Array[int] = []
	for i in range(160):
		player.position = start + Vector2(i * 2.0, 0)
		var tick := Time.get_ticks_usec()
		await process_frame
		samples.append(Time.get_ticks_usec() - tick)
	samples.sort()
	print("BENCH ", JSON.stringify({"median_us":samples[80],"p95_us":samples[151],"world":str(app.demo._viewport.size),"control":str(app.demo._room.size),"zoom":str(app.demo.world.camera.zoom)}))
	await _finish()
