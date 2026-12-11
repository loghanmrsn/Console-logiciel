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
	_check(not ResourceLoader.has_cached("res://scenes/investigation_world.tscn"), "Le menu ouvre le profil sans charger le monde")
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
	var viewport: SubViewport = app.demo._viewport
	var panel_size := Vector2i(app.demo._room.size)
	var shrink: int = app.demo._room.stretch_shrink
	_check(shrink == (2 if panel_size.x >= 900 and panel_size.y >= 420 else 1), "Budget de rendu adapté à la taille")
	_check(viewport.size == panel_size / shrink and Vector2i(viewport.get_visible_rect().size) == panel_size, "Même cadrage avec une surface de rendu réduite")
	var start: Vector2 = player.position
	await create_timer(.3).timeout
	Input.action_press("game_walk_right" if player.reserve_map_arrow else "game_right")
	await _physics_frames(12)
	Input.action_release("game_walk_right" if player.reserve_map_arrow else "game_right")
	_check(player.position.x > start.x and player.sprite.animation == "right", "Marche animée en 2D")
	_check(app.find_children("*","Node3D",true,false).is_empty(),"Aucun nœud 3D en jeu")
	_check(state.profile == before, "Profil et portefeuille conservés")
	await _capture("ville_pi_2d_challenge")
	var fountain: Node2D = app.demo.world.town_fountain
	var before_water: float = fountain.water_time
	await _frames(4)
	_check(is_equal_approx(fountain.water_time, before_water), "Jets au repos hors du champ de la caméra")
	app.demo.request_pause()
	await _frames(4)
	if DisplayServer.get_name() != "headless":
		_check(RenderingServer.viewport_get_update_mode(viewport.get_viewport_rid()) == RenderingServer.VIEWPORT_UPDATE_DISABLED, "Image du monde conservée en pause")
	app.demo.resume()
	await _frames(3)
	_check(viewport.render_target_update_mode == SubViewport.UPDATE_WHEN_VISIBLE, "Rendu du monde rétabli à la reprise")
	var previous_game: WeakRef = weakref(app.demo)
	app.demo._return_to_menu()
	await _frames(5)
	app._show_screen("profiles")
	await _frames(3)
	_check(previous_game.get_ref() == null and app.demo == null, "Libération de la partie au retour sur le profil")
	_check(not ResourceLoader.has_cached("res://assets/art/town_ground/courtyard.png"), "Le profil libère la texture de la ville")
	_check(not app.is_processing(), "Suivi analogique arrêté sur la page de profil")
	await _finish()
