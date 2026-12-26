extends SceneTree
## Original pixel layers in a 49×49 cell. Offline only.
## godot --headless --script tools/bake_walk.gd [-- /absolute/path/to/variants.png]
const DIR := "res://assets/art/character/"
const SIZE := 49
const DIRECTIONS := ["down", "up", "left", "right"]
const INK := Color("301525")
const COLORS := {
	"#": INK, "c": Color("ffd5a1"), "w": Color("fff1d2"), "p": Color("ff9691"),
	"g": Color("ffcc37"), "y": Color("fff183"), "b": Color("9b5022"),
	"e": Color("522316"), "o": Color("ed8a12"), "*": Color.WHITE
}
const BADGE := [
	"......y......",
	"....gg.gg....",
	"...g.....g...",
	".gg..g.g..gg.",
	"g...g...g...g",
	".gg..g.g..gg.",
	"...g.....g...",
	"....gg.gg....",
	"......g......"
]
const LENS := [
	"...#####...", "..#yyggg#..", ".#g.....b#.", "#g.......b#",
	"#g.......b#", "#b.......b#", "#b.......b#", "#b.......b#",
	".#b.....g#.", "..#bbggg#..", "...#####..."
]
const EYE := ["..eee..", ".eo##ee", "eo##**g", "eo##*gg", "eg###gg", ".gyygy.", "..www.."]
const TAIL := [
	"....www..", "..wwwwww.", ".wwwwccww", ".wwcc44cw", "44c44333c", "3433322.3",
	"3333221..", "222221...", "333321...", "433321...", "332221...", "22221....", "1111....."
]
var palettes: Dictionary
var palette := COLORS.duplicate()
var cell: Image
var symbol := true

func stamp(x: int, y: int, rows: Array, mirror := false) -> void:
	for j in rows.size():
		var row: String = rows[j]
		for i in row.length():
			var key := row[i]
			if key != ".":
				cell.set_pixel(x + (-i if mirror else i), y+j, palette[key])

func select_palette(fur: String, hat: String, badge: String) -> void:
	for i in 4:
		palette["1234"[i]] = Color(palettes.fur[fur][i])
		palette["ABCD"[i]] = Color(palettes.hat[hat][i])
	symbol = badge == "chevrons"

func hat(y: int, side: bool, back: bool) -> void:
	var x := 24 if not side else 26
	# Crooked crown and the underside of the brim.
	stamp(x+11 if side else x-12, y, [
		"..............BBBBB.....", "............CCCDCCBB....", "..........CCDDCBBBBBB...",
		".........CCCCCBBBBBABB..", "........CDCCCBBBBAA.ABB.", ".......CDCCCBBBBBBA..AB.",
		"......CDCCCBBBBBBBAA....", ".....CDCCCBBBBBBBBBA....", ".....CCCCBBBBBBBBBBAA...",
		"....CDCCBBBBBBBBBBBBA...", "...CDCCCBBBBBBBBBBBBAA..", "...CCCCBBBBBBBBBBBBBBA..",
		"..CCCCBBBBBBBBBBBBBBBAA.", "..CCBBgggyyyyygggggBBAA.", ".CgggyyyyyggggggggggggA.",
		".ggggBBBBBBBBBBBBBBBAggg"
	], side)
	if symbol and not back:
		if side:
			stamp(x+2,y+6,["..g..",".g.g.","g.g.g","gg..g","g.g.g",".g.g.","..g.."])
		else:
			stamp(x-6,y+4,BADGE)
	stamp(x-16,y+15,[
		".........BCCCCCCCCCCBBBB.........", "......BCCCDDDDCCCCCCCCCBBBB......",
		"....BCCDDCCCCCCCCCCCCCCCCCBBB....", "..BCCCBBBBBAAAAAAAAAAABBBBBBBB...",
		".BCCBAAAAAA###########AAAAAABBB..", "BCBAA######...........######AABB.",
		"BAA##.......................###AB", "A##............................#A"
	])

func head(y: int, side: bool, back: bool, blink: bool) -> void:
	var x := 26 if side else 24
	for sign_x in [-1,1]:
		var ear_x: int = x + sign_x*15
		stamp(ear_x,y+8,[
			".444.......", "444444.....", "43234444...", "432223344..",
			"432pp22344.", "432pppp2234", "432pppppp23", "432ppppppp2", "432ppppppp2", "432ppppppp2",
			"332pppppp22", "22222222221", ".1111111111"
		] if not back else [
			".444......","444444....","43333444..","433333334.","4333333334",
			"4333333333","4333333333","3333333333","2222333333","2222222222",".111111111"
		],sign_x>0)
		stamp(x+sign_x*15,y+18,[
			"....222211111111", "..22223332222222", ".233333333233322", ".333333333333332",
			".333333333333333", ".333333333333333", "..22333333333333", "..33333333333333",
			".433333333333333", "4433333333333333", ".333333333333333", "..33333333333333",
			"4433333333333333", ".333333333333333", "...3333333333333", "..33222333333333",
			"......2222222222", "..........111111"
		],sign_x>0)
	hat(y,side,back)
	if back:
		stamp(x-9,y+20,["222...22222...222",".22....222....22","..2.....2.....2"])
		for s in [-1,1]:
			stamp(x+s*13,y+25,["22222.","222...","......","2222..","22...."],s>0)
		return
	if side:
		stamp(x-13,y+24,["2222........","222......#######","#########ggggggg","222222222#######","222.........","..222......."])
		stamp(x+4,y+29,["...cccccccc...","..cwwwwwwwww##",".cwwwwwwwwwww#","cwwwwwwww#ww#.",".cwwwwwwww##w.","...ccccccccc.."])
		stamp(x+2,y+21,LENS)
		stamp(x+4,y+23,[".......",".......",".......","..####.","##....."] if blink else EYE)
		stamp(x-6,y+30,["..www","ww...","...ww",".ww.."])
	else:
		stamp(x-8,y+28,[
			"......ccccc......","....cwwwwwwwc....","..cwwww###wwwwc..",
			".cwwwwww#wwwwwwc.","cwwww#ww#ww#wwwwc",".cwwww##w##wwwwc.","...ccccccccccc..."
		])
		stamp(x-2,y+25,["#####","bgggb"])
		for s in [-1,1]:
			stamp(x+s*14,y+26,["####","bggg"],s>0)
			stamp(x+s*14,y+30,["..www","ww...","...ww",".ww.."],s>0)
			stamp(x+s*11,y+21,LENS,s>0)
			stamp(x+s*6-s*3,y+23,[".......",".......",".......",".#####.","##...##"] if blink else EYE,s<0)

func body(side: bool, back: bool, step: int, lift: int, swish: int) -> void:
	var x := 22 if side else 24
	if not back:
		if side:
			stamp(10+swish,29-lift,TAIL,true)
			stamp(7,39-lift,["33333333","22222222","11111111"])
		else:
			stamp(35+swish,31-lift,TAIL)
			stamp(31,41-lift,["33333333","22222222","11111111"])
	for s in [-1,1]:
		stamp(x+s*10,33-lift,[
			"......22222","....3333333","..333333333","...33333333","..433333333",
			".4333333333","43333333333","33333333333","22233333333","22222222222","..111111111"
		],s>0)
	if not back:
		stamp(x-7+(5 if side else 0),34-lift,[
			"..ccccccccccc..",".cwwwwwwwwwwwc.","cwwwwwwwwwwwwwc","..wwwwwwwwwww..",
			".wcwwwwwwwwwcw.","...wwwwwwwww...",".....wwwww.....","......cwc......",".......c......."
		])
	for s in [-1,1]:
		var foot: int = x+s*(6 if side else 4)+ (s*step*2 if side else 0)
		var dy := 2 if s*step<0 else 0
		stamp(foot-3,40-dy,[".23333.",".23333.",".23333.",".12333.",".1wwwc.","#wwwwwc","#wcwcwc",".#####."])
	if back:
		stamp(24,38-lift,["3333333333333","2222222222222","1111111111111"])
		stamp(35+swish,29-lift,TAIL)

func pose(direction: String, frame: int) -> Image:
	cell = Image.create(SIZE,SIZE,false,Image.FORMAT_RGBA8)
	var side := direction in ["left","right"]
	var lift := int(frame in [1,3,4])
	body(side,direction=="up",1 if frame==1 else (-1 if frame==3 else 0),lift,[0,1,-1,-1,-1,1][frame])
	head(2-lift,side,direction=="up",frame==5)
	# A single pixel outline follows the silhouette of the assembled layers.
	var result := cell.duplicate() as Image
	for y in range(1,SIZE-1):
		for x in range(1,SIZE-1):
			if cell.get_pixel(x,y).a == 0: continue
			for offset in [Vector2i.LEFT,Vector2i.RIGHT,Vector2i.UP,Vector2i.DOWN]:
				var p: Vector2i = Vector2i(x,y)+offset
				if cell.get_pixelv(p).a == 0: result.set_pixelv(p,INK)
	if direction=="left": result.flip_x()
	return result

func _init() -> void:
	palettes = JSON.parse_string(FileAccess.get_file_as_string(DIR+"caramiel.json"))
	select_palette("caramel","violet","chevrons")
	var atlas := Image.create(SIZE*6,SIZE*4,false,Image.FORMAT_RGBA8)
	var res := '[gd_resource type="SpriteFrames" format=3]\n\n[ext_resource type="Texture2D" path="res://assets/art/character/walk.png" id="walk"]\n'
	var animations := PackedStringArray()
	for row in DIRECTIONS.size():
		var direction: String = DIRECTIONS[row]
		for i in 6:
			var at := Vector2i(i,row)*SIZE
			atlas.blit_rect(pose(direction,i),Rect2i(0,0,SIZE,SIZE),at)
			res += '\n[sub_resource type="AtlasTexture" id="%s_%d"]\natlas = ExtResource("walk")\nregion = Rect2(%d, %d, %d, %d)\n' % [direction,i,at.x,at.y,SIZE,SIZE]
		for idle in [false,true]:
			var frames := PackedStringArray()
			for pair in ([[0,14],[4,6],[0,9],[5,1],[0,5],[4,6]] if idle else [[0,1],[1,1],[2,1],[3,1]]):
				frames.append('{"duration": %d.0, "texture": SubResource("%s_%d")}'%[pair[1],direction,pair[0]])
			animations.append('{"frames": [%s], "loop": true, "name": &"%s", "speed": 10.0}'%[", ".join(frames),("idle_" if idle else "")+direction])
	var file := FileAccess.open(DIR+"walk.tres",FileAccess.WRITE)
	file.store_string(res+"\n[resource]\nanimations = [\n"+",\n".join(animations)+"\n]\n")
	file.close()
	var err := atlas.save_png(DIR+"walk.png")
	if err == OK and not OS.get_cmdline_user_args().is_empty():
		var chart := Image.create(SIZE*8,SIZE*5,false,Image.FORMAT_RGBA8)
		var row := 0
		for fur in palettes.fur:
			var col := 0
			for hat_color in palettes.hat:
				for badge in palettes.symbols:
					select_palette(fur,hat_color,badge)
					chart.blit_rect(pose("down",0),Rect2i(0,0,SIZE,SIZE),Vector2i(col,row)*SIZE)
					col+=1
			row+=1
		err=chart.save_png(OS.get_cmdline_user_args()[0])
	quit(err)
