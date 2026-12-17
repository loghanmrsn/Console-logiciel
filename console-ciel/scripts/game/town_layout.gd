extends RefCounted
## One walkable square around the fountain. The western crossing belongs to RoadLayout.
const Road = preload("res://scripts/game/road_layout.gd")
const SchoolFacade = preload("res://scripts/game/school_facade_art.gd")
const SIZE := Vector2(4520, 3060)
const SCHOOL := Rect2(2100, 140, 1560, 380)
const SCHOOL_GROUNDS := Rect2(2010, 88, 1740, 730)
const SCHOOL_BUS := Vector2(3400, 785)
const PARK := Rect2(2090, 1150, 1040, 900)
const FOUNTAIN := Vector2(2610, 1600)
const NAMES := ["Boulangerie", "Épicerie du centre", "Pharmacie", "La Poste", "Café des amis", "Sudo Hack", "Mairie", "Médiathèque", "Bibliothèque", "Fleuriste", "Louise Michel", "Restaurant de la place"]
# Stable IDs match the decor catalogue. Moving a shop also moves its display.
const FACADES := [
	Rect2(400, 1500, 570, 270), Rect2(1110, 1500, 570, 270),
	Rect2(3950, 1150, 410, 270), Rect2(3460, 1670, 410, 270),
	Rect2(1130, 2490, 570, 270), Rect2(3460, 1150, 410, 270),
	Rect2(2325, 2490, 570, 270), Rect2(3050, 2490, 570, 270),
	Rect2(3780, 2490, 570, 270), Rect2(3950, 1670, 410, 270),
	SCHOOL, Rect2(400, 2490, 570, 270)
]

static func buildings() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for index in FACADES.size():
		var school: bool = FACADES[index] == SCHOOL
		result.append({"kind":"building", "rect":FACADES[index], "title":NAMES[index],
			"index":index, "floors":1 if school else 2 + index % 3, "school":school})
	return result

static func roads() -> Array[Rect2]:
	return [
		Rect2(64, 580, 220, 1780), Rect2(64, 580, 1936, 240),
		Rect2(1800, 580, 200, 1780), Rect2(1800, 850, 1580, 200),
		Rect2(3180, 850, 200, 1510), Rect2(64, 2160, 3316, 200)
	]

static func intersections() -> Array[Rect2]:
	var result: Array[Rect2] = []
	var streets := roads()
	for index in range(streets.size()):
		for other in range(index+1,streets.size()):
			if streets[index].intersects(streets[other]): result.append(streets[index].intersection(streets[other]))
	return result
static func crosswalks() -> Array[Rect2]:
	return [Road.CROSSING, Rect2(1800, 1545, 200, 110), Rect2(2555, 850, 110, 200),
		Rect2(2555, 2160, 110, 200), Rect2(3180, 1545, 200, 110), Rect2(850, 2160, 110, 200)]

static func roundabouts() -> Array[Vector2]:
	return [Vector2(1900, 950), Vector2(3280, 2260)]

static func props() -> Array[Dictionary]:
	var result: Array[Dictionary] = [
		{"kind":"fountain", "rect":Rect2(FOUNTAIN - Vector2(95,95), Vector2(190,190))},
		{"kind":"shelter", "rect":Rect2(1080,850,170,22)},
		{"kind":"daily_board", "rect":Rect2(FOUNTAIN + Vector2(170,-80), Vector2(155,22))},
		{"kind":"internat", "rect":Rect2(3820,210,570,310)},
		{"kind":"school_shelter", "rect":Rect2(SCHOOL_BUS - Vector2(105,54), Vector2(210,30))},
		{"kind":"campus_planter", "rect":Rect2(2150,650,140,90)},
		{"kind":"campus_planter", "rect":Rect2(2580,630,420,100)},
		{"kind":"campus_bench", "rect":Rect2(2140,562,165,36)},
		{"kind":"campus_bench", "rect":Rect2(3040,580,180,36)}
	]
	result.append_array(forecourt_specs())
	for point in roundabouts():
		result.append({"kind":"island","rect":Rect2(point-Vector2(65,65),Vector2(130,130))})
	for at in [Vector2(2190,1290), Vector2(2980,1290), Vector2(2190,1860), Vector2(2980,1860),
			Vector2(3900,750), Vector2(4280,750), Vector2(1950,2670), Vector2(3620,2240), Vector2(4260,2240)]:
		result.append({"kind":"tree", "rect":Rect2(at,Vector2(60,60))})
	for at in [Vector2(2310,1360),Vector2(2730,1830),Vector2(4030,760),Vector2(3890,2250)]:
		result.append({"kind":"bench", "rect":Rect2(at,Vector2(180,45))})
	for x in [1730, 3420, 4400]:
		for y in [1450, 2090, 2870]:
			result.append({"kind":"lamp", "rect":Rect2(x,y,18,18)})
	for point in [Vector2(2700,1080),Vector2(2500,2120)]:
		result.append({"kind":"signal", "rect":Rect2(point,Vector2(20,20))})
	# Terraces stay beside the central doorway, with a clear route to the road.
	for building in buildings():
		if not preload("res://scripts/game/storefront_art.gd").is_food(building.title): continue
		var rect: Rect2=building.rect
		for x in [rect.position.x+70,rect.end.x-70]:
			var center := Vector2(x,rect.end.y+(76 if x==rect.position.x+70 else 68))
			result.append({"kind":"cafe_table","rect":Rect2(center-Vector2(32,32),Vector2(64,64))})
			for y in ([40] if x==rect.position.x+70 else [-40,40]): result.append({"kind":"cafe_chair","rect":Rect2(center+Vector2(-11,y-10),Vector2(22,20))})
		result.append({"kind":"menu_board","rect":Rect2(rect.get_center().x+45,rect.end.y+46,42,22)})
	return result
static var _forecourt_catalog: Dictionary = {}
static func forecourt_specs() -> Array[Dictionary]:
	if _forecourt_catalog.is_empty():
		_forecourt_catalog=JSON.parse_string(FileAccess.get_file_as_string("res://data/town_forecourts.json"))
	var facades := buildings()
	var result: Array[Dictionary] = []
	for entry in _forecourt_catalog.decorations:
		var at: Vector2
		if entry.has("at"): at=Vector2(entry.at[0],entry.at[1])
		else:
			var facade: Rect2=facades[int(entry.building)].rect
			at=Vector2(facade.position.x+entry.offset[0],facade.end.y+entry.offset[1])
		var owner := str(int(entry.building)) if entry.building is float else str(entry.building)
		result.append({"kind":entry.kind,"rect":Rect2(at,Vector2(entry.size[0],entry.size[1])),"forecourt_owner":owner})
	return result
static func solid_specs() -> Array[Dictionary]:
	var result: Array[Dictionary] = buildings()
	result.append_array(props())
	return result
static func interactions() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for b in buildings():
		if b.title not in ["Sudo Hack","Louise Michel"]: continue
		var at: Vector2=SchoolFacade.entrance(b.rect) if b.school else b.rect.get_center()+Vector2(0,b.rect.size.y*.5+65)
		result.append({"id":"town_walk_ctf" if b.title == "Sudo Hack" else "town_walk_school", "label":b.title+" · accès à pied", "at":at,"radius":95.0})
	return result
static func pedestrian_routes() -> Array[PackedVector2Array]:
	return [
		PackedVector2Array([Vector2(2060,1120),Vector2(3150,1120),Vector2(3150,2080),Vector2(2060,2080)]),
		PackedVector2Array([Vector2(350,1320),Vector2(1710,1320),Vector2(1710,2050),Vector2(350,2050)])
	]

static func car_route() -> PackedVector2Array:
	return PackedVector2Array([Vector2(2140,950), Vector2(3280,950), Vector2(3280,1600),
		Vector2(3280,2040), Vector2(3090,2260), Vector2(1900,2260), Vector2(1900,1150)])

static var _road_bounds: Array[Rect2] = []
static func on_road(at: Vector2) -> bool:
	if _road_bounds.is_empty():
		for road in roads():
			_road_bounds.append(road.grow(15))
	for bounds in _road_bounds:
		if bounds.has_point(at): return true
	return false
