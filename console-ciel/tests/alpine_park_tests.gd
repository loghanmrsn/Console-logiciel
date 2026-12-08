extends "res://tests/character_ui_tests.gd"

func _run() -> void:
	await process_frame
	saves=root.get_node("SaveService");profiles=root.get_node("ProfileService");state=root.get_node("AppState");settings=root.get_node("SettingsService");router=root.get_node("SceneRouter");controllers=root.get_node("ControllerService")
	controllers.debug_set_devices([0])
	test_root="user://tests/park_%s"%Time.get_ticks_usec();saves.root_path=test_root;settings.storage_root=test_root
	captures="--screenshots" in OS.get_cmdline_user_args() and DisplayServer.get_name()!="headless"
	root.size=Vector2i(1280,900)
	app=load("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	await _frames(20)
	_check(profiles.use_dev_profile().ok, "Profil isolé")
	var before: Dictionary = state.profile.duplicate(true)
	app._show_screen("home")
	await _frames(4)
	await _activate("home_alpine_park", true)
	var panel = _find("campus_3d_panel")
	var world = panel.world
	await _frames(12)
	_check(world.zone == "alpine_park", "Promenade accessible depuis l’accueil")
	await _capture("jardin")
	for id in ["water_bed", "refuge_bell", "overlook", "park_return"]:
		world.teleport(world._targets[id]+Vector3(0,.1,.4))
		for tick in 18: await physics_frame
		_check(world.actor.is_on_floor() and world.nearest == id, "Accès au sol : "+id)
		if id == "overlook": await _capture("sommet")
		world.interact()
		await _frames(2)
		if id == "water_bed": _check(world.scenery.get_node_or_null("Arrosage") != null, "Arrosage visible")
		if id == "refuge_bell": _check(not world.scenery.find_children("*","AudioStreamPlayer3D",false,false).is_empty(), "Cloche du refuge")
		if id == "overlook":
			_check(panel.dialog != null, "Panorama interactif")
			await _activate("campus_choice_0",true)
	_check(world.zone == "square","Retour sur la place")
	world.teleport(Vector3(-3,.05,3.8))
	await create_timer(.3).timeout
	world.interact()
	await _frames(4)
	_check(world.zone == "alpine_park","Accès depuis le parvis")
	world.teleport(Vector3(0,.05,-3))
	Input.action_press("game_up")
	for tick in 240: await physics_frame
	Input.action_release("game_up")
	_check(world.actor.position.y > 2 and world.actor.position.z < -14,"Montée à pied sur le sentier")
	_check(state.profile == before, "Balade libre sans modification des missions ou du solde")
	await _finish()
