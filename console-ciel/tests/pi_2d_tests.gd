extends "res://tests/school_ui_tests.gd"
const Town = preload("res://scripts/game/town_layout.gd")
const Campus = preload("res://scripts/game/campus_layout.gd")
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
	var before: Dictionary = state.profile.duplicate(true)
	app._show_screen("shop")
	await _frames(4)
	_check(_find("shop_wallet") != null and _find("wardrobe_shop") == null,"Boutique 2D disponible")
	app._show_screen("campus3d")
	await _frames(4)
	_check(app.screen == "home","Pas de chargement 3D par navigation directe")
	await _activate("continue_game",true)
	var player = app.demo.world.player
	_check(player.avatar3d == null and player.sprite.visible, "Personnage 2D visible")
	_check(app.demo._viewport.disable_3d, "Vue du jeu rendue en 2D")
	var start: Vector2 = player.position
	await create_timer(.3).timeout
	Input.action_press("game_walk_right" if player.reserve_map_arrow else "game_right")
	await _physics_frames(12)
	Input.action_release("game_walk_right" if player.reserve_map_arrow else "game_right")
	_check(player.position.x > start.x and player.sprite.animation == "right", "Marche animée en 2D")
	_check(app.find_children("*","Node3D",true,false).is_empty(),"Aucun nœud 3D en jeu")
	_check(state.profile == before, "Profil et portefeuille conservés")
	await _capture("ville_pi_2d_challenge")
	await _finish()
