extends Node
## Compatibility for old requests. No purchase or equipment write is allowed.
func current() -> Dictionary:
	return {"appearance": {"model": "caramiel"}, "owned": []}

func purchase(_slot: String, _id: String) -> Dictionary:
	return SaveService._fail("Les tenues sont indisponibles.")

func apply(_appearance: Dictionary) -> Dictionary:
	return SaveService._fail("Caramiel est déjà équipé.")
