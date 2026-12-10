extends RefCounted

## Canvas draw commands need a live Texture2D. Keep the references on their
## drawing node so leaving the room releases them. Godot shares matching paths.
static func for_canvas(canvas: CanvasItem, path: String) -> Texture2D:
	const KEY := &"_scenery_textures"
	if not canvas.has_meta(KEY):
		canvas.set_meta(KEY, {})
	var textures: Dictionary = canvas.get_meta(KEY)
	if not textures.has(path):
		textures[path] = load(path)
	return textures[path]
