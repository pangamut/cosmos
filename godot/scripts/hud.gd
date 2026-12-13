## Controls and world stats in the top-left corner while flying.
extends Control

const Palette := preload("res://scripts/palette.gd")
const FlyCamera := preload("res://scripts/fly_camera.gd")

var camera: FlyCamera
var star_count := 0
var galaxy_count := 0
var nebula_count := 0


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	# Let mouse movement through to the camera.
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	queue_redraw()  # speed changes with the mouse wheel


func _draw() -> void:
	var lines := [
		# text, baseline y, font size, color
		["COSMOS - UNIVERSE EXPLORATION", 35, 25, Palette.WHITE],
		["WASD / ZQSD: MOVEMENT", 65, 18, Palette.LIGHTGRAY],
		["MOUSE: LOOK AROUND", 90, 18, Palette.LIGHTGRAY],
		["RIGHT STICK: LOOK AROUND", 115, 18, Palette.LIGHTGRAY],
		["SPACE / SHIFT: UP / DOWN", 140, 18, Palette.LIGHTGRAY],
		["ESC: PAUSE MENU", 165, 18, Palette.YELLOW],
		["MOUSE WHEEL: CHANGE SPEED", 190, 16, Palette.LIGHTGRAY],
		["SPEED: %.1f" % (camera.move_speed if camera else 0.0), 220, 16, Palette.WHITE],
		["STARS: %d" % star_count, 250, 16, Palette.SKYBLUE],
		["GALAXIES: %d" % galaxy_count, 275, 16, Color(0.7, 0.5, 1.0)],
		["NEBULAE: %d" % nebula_count, 300, 16, Color(0.3, 0.7, 1.0)],
	]

	var font := get_theme_default_font()
	for line in lines:
		draw_string(font, Vector2(20, line[1]), line[0],
			HORIZONTAL_ALIGNMENT_LEFT, -1, line[2], line[3])
