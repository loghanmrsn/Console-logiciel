extends "res://tests/chapter_ui_tests.gd"
## Runs the shipped UI, save migration and world with isolated files.
const LegacyCatalog := preload("res://scripts/services/character_catalog.gd")
const FRAMES := preload("res://assets/art/character/walk.tres")

func _run() -> void:
	await process_frame
	saves = root.get_node("SaveService")
	profiles = root.get_node("ProfileService")
	settings = root.get_node("SettingsService")
	state = root.get_node("AppState")
	shop = root.get_node("ShopService")
	router = root.get_node("SceneRouter")
	controllers = root.get_node("ControllerService")
	controllers.debug_set_devices([0])
	test_root = "user://tests/caramiel_%s" % Time.get_ticks_usec()
	saves.root_path = test_root
	settings.storage_root = test_root
	state.clear_profile()
	captures = "--screenshots" in OS.get_cmdline_user_args() and DisplayServer.get_name() != "headless"
	root.size = Vector2i(1280,720)
	app = load("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	await _frames(25)
	app._open_editor("")
	await _frames(5)
	_check(_find("profile_avatar_preview").FRAMES == FRAMES, "Aperçu de Caramiel")
	for id in ["profile_tab_avatars", "profile_tab_images", "profile_avatar_gallery", "open_profile_images"]:
		_check(_find(id) == null, "Sélecteur retiré : " + id)
	app.name_edit.text = "Noisette"
	app._submit_profile()
	await _frames(5)
	_check(app.screen == "home" and state.profile.display_name == "Noisette", "Profil créé depuis l’éditeur")
	_check(state.profile.equipped.avatar == "avatar_default" and shop.item("avatar_default").name == "Caramiel", "Caramiel par défaut")
	_check(state.profile.wallet.points == 0 and shop.item("avatar_default").price == 0, "Gratuit")
	_check(not profiles.update_profile("Noisette", "avatar_sun").ok, "Ancien sélecteur refusé")
	var legacy: Dictionary = load("res://scripts/services/dev_profile.gd").build().data
	legacy.erase("role")
	legacy.id = "caramiel_legacy"
	legacy.display_name = "Cannelle"
	legacy.progress.room_id = "school_reception"
	legacy.progress.checkpoint_id = "school_reception_entry"
	legacy.owned_items.append_array(["avatar_orbit","avatar_leaf","avatar_sun","theme_sable","game_test_1"])
	legacy.equipped.avatar = "avatar_orbit"
	legacy.equipped.theme = "theme_sable"
	legacy.avatar_image = "portrait.png"
	legacy.character = LegacyCatalog.defaults()
	legacy.character.appearance.model = "rabbit"
	legacy.character.appearance.top = "hoodie"
	legacy.character.owned.append("top/hoodie")
	_check(LegacyCatalog.valid(legacy.character), "Ancienne tenue réellement compatible avec le schéma précédent")
	var missing_skin := legacy.duplicate(true)
	missing_skin.equipped.avatar = "avatar_disparu"
	missing_skin.owned_items.erase("avatar_default")
	var fallback: Dictionary = saves.validate_profile(missing_skin)
	_check(fallback.ok and fallback.data.equipped.avatar == "avatar_default" and "avatar_default" in fallback.data.owned_items, "Repli si le skin a disparu du catalogue")
	var path: String = saves._path("profiles/%s.json" % legacy.id)
	var raw := JSON.stringify(legacy)
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(raw)
	file.close()
	var prefs: Dictionary = settings.current.duplicate(true)
	state.clear_profile()
	saves.simulate_write_failure = true
	_check(not profiles.select_profile(legacy.id).ok and FileAccess.get_file_as_string(path) == raw, "Migration interrompue sans écraser la sauvegarde")
	saves.simulate_write_failure = false
	_check(profiles.refresh().ok and profiles.issues.is_empty(), "Liste des anciens profils")
	_check(profiles.select_profile(legacy.id).ok, "Migration à la sélection")
	_check(FileAccess.get_file_as_string(path + ".bak") == raw, "Copie originale conservée")
	var loaded: Dictionary = saves.read_profile(legacy.id)
	_check(loaded.ok and not loaded.migration_required and loaded.data == state.profile, "Migration persistée une seule fois")
	_check(state.profile.progress == legacy.progress and state.profile.rewarded_missions == legacy.rewarded_missions, "Progression et récompenses inchangées")
	_check(state.profile.wallet == legacy.wallet and settings.current == prefs, "Solde et réglages intacts")
	_check(state.profile.equipped.theme == "theme_sable" and "game_test_1" in state.profile.owned_items, "Thème et jeu conservés")
	_check(state.profile.equipped.avatar == "avatar_default" and not state.profile.has("character") and not state.profile.has("avatar_image"), "Seul Caramiel subsiste")
	var wardrobe = root.get_node("CharacterService")
	for id in ["avatar_orbit","avatar_sun","avatar_leaf"]:
		_check(id not in state.profile.owned_items and not shop.purchase(id).ok and not shop.equip(id).ok, "Achat et équipement bloqués : "+id)
	_check(not wardrobe.purchase("top","sweater").ok and not wardrobe.apply(legacy.character.appearance).ok and state.profile == loaded.data, "Aucune transaction de tenue")
	for screen in ["character","character_walk"]:
		app._show_screen(screen)
		await _frames(3)
		_check(app.screen == "home","Ancien accès neutralisé")
	app._show_screen("shop")
	await _frames(4)
	_check(_find("shop_filter").item_count == 4, "Tout, thèmes, cadres, jeux")
	for id in ["product_avatar_default","product_avatar_orbit","wardrobe_shop","shop_dressing","shop_character"]:
		_check(_find(id) == null, "Absent de la boutique : "+id)
	for id in ["frame_round","theme_sable","game_test_1"]:
		_check(_find("product_"+id) != null, "Article conservé : "+id)
	await _capture("boutique")
	await _activate("shop_inventory", true)
	_check(app.shop_inventory and _find("product_avatar_default") == null and _find("product_game_test_1") != null, "Inventaire accessible à la manette sans ancien avatar")
	_check(shop.purchase("frame_round").ok and shop.equip("frame_round").ok, "Achat et équipement d’un cadre")
	_check(profiles.select_profile(legacy.id).ok and state.profile.wallet.points == legacy.wallet.points - 20 and state.profile.equipped.frame == "frame_round" and not state.profile.has("character"), "Un seul débit après rechargement")
	app._show_screen("game")
	await _frames(12)
	var player = app.demo.world.player
	_check(player.sprite.sprite_frames == FRAMES and player.sprite.texture_filter == CanvasItem.TEXTURE_FILTER_NEAREST, "Atlas sans lissage")
	_check(app.demo.world.room_id == "school_reception", "Reprise dans le lycée")
	if app.demo.campus_map.expanded: app.demo.campus_map.toggle_map()
	for direction in ["right","left","up","down"]:
		var action: String = "game_walk_right" if player.reserve_map_arrow and direction=="right" else "game_"+direction
		var start: Vector2 = player.position
		Input.action_press(action)
		await _physics_frames(9)
		_check(player.position != start and player.sprite.animation == direction and player.sprite.is_playing(), "Marche : " + direction)
		Input.action_release(action)
		await _physics_frames(4)
		_check(player.velocity == Vector2.ZERO and player.sprite.animation == "idle_"+direction and player.sprite.is_playing(), "Repos : " + direction)
	_check(app.demo._room.texture_filter == CanvasItem.TEXTURE_FILTER_NEAREST, "Agrandissement du rendu Pi sans lissage")
	settings.current.reduce_motion = true
	await _physics_frames(3)
	_check(not player.sprite.is_playing(), "Réduction des animations au repos")
	settings.current.reduce_motion = false
	player.position = Vector2(865,600)
	player.reset_physics_interpolation()
	await _frames(12)
	await _capture("caramiel")
	await _finish()
