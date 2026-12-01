extends RefCounted
## The local calendar determines the pair. Both town views use the same receipt.
const REWARD := 15
const TASKS := [
	["La pompe de la place", "La pompe vibre et le débit baisse. Quelle première action choisir ?", "Couper l’alimentation avant de contrôler le filtre", "Démonter la pompe en marche", 0, "Le filtre se contrôle après la mise hors tension."],
	["Une affiche accessible", "Quel texte sera le plus lisible sur une affiche blanche ?", "Jaune pâle", "Bleu nuit", 1, "Un contraste élevé facilite la lecture."],
	["Le poste de la mairie", "Un poste filaire perd sa connexion. Que vérifier en premier ?", "Le câble réseau et ses voyants", "Le volume sonore", 0, "Les voyants du port renseignent sur la liaison."],
	["Le prêt de livres", "Comment protéger le fichier des prêts de la bibliothèque ?", "Garder une seule copie sur le bureau", "Faire une sauvegarde et vérifier sa restauration", 1, "Une restauration testée permet de retrouver les données."],
	["La serre du fleuriste", "Quel capteur indique quand la terre a besoin d’eau ?", "Un capteur d’humidité du sol", "Un détecteur de mouvement", 0, "La mesure dans le sol permet d’adapter l’arrosage."],
	["Le colis inattendu", "Un SMS de livraison demande un paiement par lien. Comment vérifier ?", "Envoyer son numéro de carte", "Consulter le suivi via le site habituel", 1, "Le suivi officiel permet de vérifier la demande."]
]

static func today() -> String:
	return Time.get_date_string_from_system()

static func valid(record: Variant) -> bool:
	if not record is Dictionary or not record.get("day") is String:
		return false
	var day: String = record.day
	var parts := day.split("-")
	if parts.size() != 3 or parts[0].length() != 4 or parts[1].length() != 2 or parts[2].length() != 2:
		return false
	for part in parts:
		if not part.is_valid_int() or not part[0].is_valid_int():
			return false
	var month := parts[1].to_int()
	var month_day := parts[2].to_int()
	if month < 1 or month > 12 or month_day < 1 or month_day > 31:
		return false
	var mask = record.get("mask")
	return (typeof(mask) in [TYPE_INT, TYPE_FLOAT] and mask == int(mask) and mask >= 0 and mask <= 3
		and Time.get_date_string_from_unix_time(Time.get_unix_time_from_datetime_string(day)) == day)

static func task(day: String, slot: int) -> Array:
	var ordinal := floori(Time.get_unix_time_from_datetime_string(day) / 86400.0)
	return TASKS[posmod(ordinal + slot * 3, TASKS.size())]

static func completed(profile: Dictionary, day: String) -> int:
	var receipt: Dictionary = profile.get("daily_board", {})
	return int(receipt.get("mask", 0)) if receipt.get("day") == day else 0

static func submit(state: Node, saves: Node, day: String, slot: int, choice: int) -> String:
	if day != today() or slot not in [0, 1] or state.profile.is_empty():
		return "Cette mission a expiré. Consultez le panneau du jour."
	if state.profile.get("daily_board", {}).get("day", "") > day:
		return "Le prochain tableau sera disponible après la dernière date enregistrée."
	var mask := completed(state.profile, day)
	if mask & (1 << slot):
		return "Récompense déjà reçue."
	var mission := task(day, slot)
	if choice != mission[4]:
		return mission[5] + " Réessayez au panneau."
	var document: Dictionary = state.profile.duplicate(true)
	document.daily_board = {"day": day, "mask": mask | (1 << slot)}
	document.wallet.points += REWARD
	var saved: Dictionary = saves.write_profile(document)
	if not saved.ok:
		return saved.error
	state.commit_profile(saved.data)
	return "Mission accomplie ! +%d points. %s" % [REWARD, mission[5]]

static func show_board(state: Node, saves: Node, show_dialog: Callable, close: Callable) -> void:
	var day := today()
	var mask := completed(state.profile, day)
	var choices: Array = []
	for slot in 2:
		if mask & (1 << slot):
			continue
		var select := show_mission.bind(state, saves, show_dialog, close, day, slot)
		choices.append({"text": task(day, slot)[0], "action": select})
	var body := "Deux services à rendre aujourd’hui. Chaque mission rapporte %d points." % REWARD
	if choices.is_empty():
		body = "Les deux missions sont terminées. Revenez demain !"
	choices.append({"text": "Fermer", "action": close})
	show_dialog.call("Missions quotidiennes", body, choices)

static func show_mission(state: Node, saves: Node, show_dialog: Callable, close: Callable, day: String, slot: int) -> void:
	var mission := task(day, slot)
	var answers: Array = []
	for index in 2:
		var answer := show_result.bind(state, saves, show_dialog, close, day, slot, index)
		answers.append({"text": mission[2 + index], "action": answer})
	answers.append({"text": "Fermer", "action": close})
	show_dialog.call(mission[0], mission[1], answers)

static func show_result(state: Node, saves: Node, show_dialog: Callable, close: Callable, day: String, slot: int, index: int) -> void:
	var report := submit(state, saves, day, slot, index)
	var back := show_board.bind(state, saves, show_dialog, close)
	show_dialog.call(task(day, slot)[0], report, [{"text": "Retour au panneau", "action": back}])
