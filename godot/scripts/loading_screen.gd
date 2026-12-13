## 5-second intro: star field, a growing purple sphere and a progress bar.
extends Control

signal finished

const Palette := preload("res://scripts/palette.gd")

const DURATION := 5.0
const SPHERE_COLOR := Color(0.4, 0.12, 0.75)

# The Rust version looks at a sphere of radius 2 * progress from (0, 3, 12)
# with a 45° field of view. A flat-shaded sphere is a circle on screen,
# so we draw that circle directly.
const CAMERA_DISTANCE := 12.369317  # sqrt(3² + 12²)
const HALF_FOV := deg_to_rad(22.5)

var star_positions := PackedVector3Array()
var star_sizes := PackedFloat32Array()
var star_colors := PackedColorArray()

var _elapsed := 0.0
var _done := false


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(delta: float) -> void:
	_elapsed += delta
	queue_redraw()

	if _elapsed >= DURATION and not _done:
		_done = true
		finished.emit()


func _draw() -> void:
	var w := size.x
	var h := size.y
	var progress := clampf(_elapsed / DURATION, 0.0, 1.0)
	var font := get_theme_default_font()

	# Stars, projected flat onto the screen
	for i in star_positions.size():
		var p := star_positions[i]
		var x := (p.x + 150.0) / 300.0 * w
		var y := (p.y + 100.0) / 200.0 * h
		draw_circle(Vector2(x, y), star_sizes[i] * 5.0, star_colors[i])

	# Growing sphere in the middle of the screen
	if progress > 0.01:
		var sphere_radius := 2.0 * progress
		var angular_radius := asin(sphere_radius / CAMERA_DISTANCE)
		var pixel_radius := tan(angular_radius) / tan(HALF_FOV) * h / 2.0
		draw_circle(Vector2(w, h) / 2.0, pixel_radius, SPHERE_COLOR)

	# Title
	var title := "COSMOS"
	var title_width := font.get_string_size(title, HORIZONTAL_ALIGNMENT_LEFT, -1, 56).x
	draw_string(font, Vector2((w - title_width) / 2.0, h / 2.0 + 20.0), title,
		HORIZONTAL_ALIGNMENT_LEFT, -1, 56, Palette.WHITE)

	# Progress bar
	var bar_width := w * 0.5
	var bar_x := (w - bar_width) / 2.0
	var bar_y := h * 0.88

	draw_rect(Rect2(bar_x, bar_y, bar_width, 3.0), Palette.DARKGRAY)
	draw_rect(Rect2(bar_x, bar_y, bar_width * progress, 3.0), Palette.PURPLE)

	draw_string(font, Vector2(bar_x, bar_y - 15.0), "INITIALIZING THE UNIVERSE...",
		HORIZONTAL_ALIGNMENT_LEFT, -1, 16, Palette.LIGHTGRAY)
