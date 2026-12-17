extends "res://tests/school_ui_tests.gd"

const Board = preload("res://scripts/game/daily_board.gd")
const Town = preload("res://scripts/game/town_layout.gd")

func _run() -> void:
	await process_frame
	saves = root.get_node("SaveService")
	profiles = root.get_node("ProfileService")
	state = root.get_node("AppState")
	settings = root.get_node("SettingsService")
	router = root.get_node("SceneRouter")
	controllers = root.get_node("ControllerService")
	controllers.debug_set_devices([0])
	test_root = "user://tests/daily_%s" % Time.get_ticks_usec()
	saves.root_path = test_root
	settings.storage_root = test_root
	captures = "--screenshots" in OS.get_cmdline_user_args() and DisplayServer.get_name() != "headless"
	root.size = Vector2i(800, 480)
	_check(profiles.use_dev_profile().ok, "Profil isolé")
	var document: Dictionary = state.profile.duplicate(true)
	document.progress.room_id = "courtyard"
	document.progress.checkpoint_id = "from_first"
	state.commit_profile(saves.write_profile(document).data)
	var previous: Dictionary = state.profile.duplicate(true)
	var initial: int = previous.wallet.points
	var day := Board.today()
	_check(not previous.has("daily_board"), "Un ancien profil reste utilisable")
	_check(Board.task(day, 0) != Board.task(day, 1), "Deux missions distinctes")
	_check(Board.task("2026-11-18", 0) != Board.task("2026-11-19", 0), "Rotation au changement de date")
	app = load("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	await _frames(25)
	app._show_screen("home")
	await _frames(4)
	await _activate("continue_game", true)
	var world = app.demo.world
	for prop in Town.props():
		if prop.kind == "internat":
			world.player.position = prop.rect.get_center() + Vector2(0,200)
			world.player.reset_physics_interpolation()
			Input.action_press("game_up")
			await _physics_frames(45)
			Input.action_release("game_up")
			_check(world.player.position.y >= prop.rect.end.y and world.target_id.is_empty(), "Chantier fermé, sans entrée interactive")
			await _capture("internat_challenge")
	world.player.position = world.get_interactable("daily_board").position
	world.player.reset_physics_interpolation()
	await _physics_frames(15)
	_check(world.target_id == "daily_board", "Panneau accessible sur la place")
	await _capture("place_challenge")
	await _key(KEY_SPACE)
	await _frames(4)
	await _activate("daily_choice_0", true)
	await _activate("daily_choice_%d" % (1 - Board.task(day, 0)[4]))
	_check(state.profile == previous, "Une erreur conserve tout le profil")
	await _activate("daily_choice_0")
	await _activate("daily_choice_0")
	await _activate("daily_choice_%d" % Board.task(day, 0)[4], true)
	app.demo._close_overlay()
	_check(state.profile.wallet.points == initial + Board.REWARD, "Première récompense via la manette")
	Board.submit(state, saves, day, 0, Board.task(day, 0)[4])
	Board.submit(state, saves, "2000-01-01", 1, 0)
	_check(state.profile.wallet.points == initial + Board.REWARD, "Aucun double paiement ni paiement expiré")
	state.commit_profile(saves.read_profile(previous.id).data)
	app._show_screen("game")
	await _frames(12)
	var target = app.demo.world.get_interactable("daily_board")
	app.demo.world.player.position = target.position
	app.demo.world.player.reset_physics_interpolation()
	await _physics_frames(5)
	_check(app.demo.world.target_id == "daily_board", "Panneau accessible dans la ville")
	await _key(KEY_SPACE)
	await _frames(4)
	_check(_find("daily_choice_0").text == Board.task(day, 1)[0], "La ville présente la seconde mission après rechargement")
	await _capture("tableau_challenge")
	await _activate("daily_choice_0")
	await _activate("daily_choice_%d" % Board.task(day, 1)[4])
	await _activate("daily_choice_0")
	_check(_find("daily_choice_0").text == "Fermer", "Le panneau annonce la fin des missions")
	await _activate("daily_choice_0")
	var stored: Dictionary = saves.read_profile(previous.id).data
	_check(stored.daily_board == {"day": day, "mask": 3}, "Les deux récompenses sont enregistrées")
	previous.wallet.points += 2 * Board.REWARD
	stored.erase("daily_board")
	_check(stored == previous, "Toutes les autres données de jeu sont préservées")
	await _finish()
