extends SceneTree
# Combine the original rendered layers, with a transparent gutter at each edge.
func _init() -> void:
	var dir := OS.get_cmdline_user_args()[0]
	var dest := OS.get_cmdline_user_args()[1]
	var regions := []
	for file in DirAccess.get_files_at(dir):
		if not file.ends_with(".png") or file=="resume.png": continue
		var img := Image.load_from_file(dir.path_join(file))
		regions.append({"name":file.get_basename(),"image":img})
	var index := FileAccess.open(dest.path_join("atlas.txt"),FileAccess.WRITE)
	for layer in ["town","ui"]:
		var group := []
		for entry in regions:
			var town: bool = entry.name.begins_with("prop") or entry.name == "water"
			if town == (layer=="town"): group.append(entry)
		pack(group,layer,dest,index)
	index.close()
	quit()

func pack(regions: Array, layer: String, dest: String, index: FileAccess) -> void:
	regions.sort_custom(func(a,b): return a.image.get_height()>b.image.get_height())
	var atlas := Image.create(2048,2048,false,Image.FORMAT_RGBA8)
	var p := Vector2i.ONE
	var floor_y := 0
	for entry in regions:
		var s: Vector2i = entry.image.get_size()
		if p.x+s.x>=2048:
			p=Vector2i(1,floor_y+1)
		assert(p.y+s.y<2048)
		atlas.blit_rect(entry.image,Rect2i(Vector2i.ZERO,s),p)
		index.store_line("%s %d %d %d %d" % [entry.name,p.x,p.y,s.x,s.y])
		p.x+=s.x+2
		floor_y=maxi(floor_y,p.y+s.y+1)
	print(floor_y)
	assert(atlas.get_region(Rect2i(0,0,2048,floor_y)).save_png(dest.path_join(layer+".png"))==OK)

