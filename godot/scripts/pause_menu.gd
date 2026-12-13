## Pause menu over the frozen world: resume, mouse sensitivity, quit.
## Only processes while the tree is paused.
extends Control

signal resume_requested
signal sensitivity_changed(value: float)

const Palette := preload("res://scripts/palette.gd")

const BUTTON_WIDTH := 300.0
const BUTTON_HEIGHT := 55.0
const SMALL_BUTTON := Vector2(65.0, 45.0)

const SENSITIVITY_STEP := 0.001
const SENSITIVITY_MIN := 0.001
const SENSITIVITY_MAX := 0.02

var mouse_sensitivity := 0.003:
	set(value):
		mouse_sensitivity = clampf(value, SENSITIVITY_MIN, SENSITIVITY_MAX)
		queue_redraw()

var _resume_button: Button
var _minus_button: Button
var _plus_button: Button
var _quit_button: Button


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	process_mode = Node.PROCESS_MODE_WHEN_PAUSED

	_resume_button = _make_button("RESUME", func(): resume_requested.emit())
	_minus_button = _make_button("-", func(): _change_sensitivity(-SENSITIVITY_STEP))
	_plus_button = _make_button("+", func(): _change_sensitivity(SENSITIVITY_STEP))
	_quit_button = _make_button("QUIT GAME", func(): get_tree().quit())

	resized.connect(_layout)
	_layout()


func _change_sensitivity(step: float) -> void:
	mouse_sensitivity += step
	sensitivity_changed.emit(mouse_sensitivity)


func _layout() -> void:
	var w := size.x
	var h := size.y
	var x := (w - BUTTON_WIDTH) / 2.0
	var setting_y := h * 0.48

	_resume_button.position = Vector2(x, h * 0.35)
	_resume_button.size = Vector2(BUTTON_WIDTH, BUTTON_HEIGHT)

	_minus_button.position = Vector2(x, setting_y + 15.0)
	_minus_button.size = SMALL_BUTTON

	_plus_button.position = Vector2(x + BUTTON_WIDTH - SMALL_BUTTON.x, setting_y + 15.0)
	_plus_button.size = SMALL_BUTTON

	_quit_button.position = Vector2(x, h * 0.72)
	_quit_button.size = Vector2(BUTTON_WIDTH, BUTTON_HEIGHT)

	queue_redraw()


func _draw() -> void:
	var w := size.x
	var h := size.y
	var font := get_theme_default_font()

	# Dark overlay; the frozen world shows through
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.0, 0.02, 0.75))

	_draw_centered(font, "COSMOS", h * 0.19, 60, Palette.WHITE)
	_draw_centered(font, "GAME PAUSED", h * 0.25, 22, Palette.LIGHTGRAY)

	draw_string(font, Vector2((w - BUTTON_WIDTH) / 2.0, h * 0.48),
		"MOUSE SENSITIVITY: %.3f" % mouse_sensitivity,
		HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Palette.WHITE)

	_draw_centered(font, "PRESS ESC TO RESUME", h * 0.88, 16, Palette.GRAY)


func _draw_centered(font: Font, text: String, baseline: float, font_size: int, color: Color) -> void:
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x
	draw_string(font, Vector2((size.x - width) / 2.0, baseline), text,
		HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, color)


func _make_button(text: String, on_pressed: Callable) -> Button:
	var button := Button.new()
	button.text = text
	# Mouse only, like the original; keeps Space/Enter from triggering buttons.
	button.focus_mode = Control.FOCUS_NONE
	button.add_theme_font_size_override("font_size", 24)
	button.add_theme_color_override("font_color", Palette.WHITE)
	button.add_theme_color_override("font_hover_color", Palette.WHITE)
	button.add_theme_color_override("font_pressed_color", Palette.WHITE)
	button.add_theme_stylebox_override("normal", _button_style(Color(0.12, 0.10, 0.22)))
	button.add_theme_stylebox_override("hover", _button_style(Color(0.35, 0.18, 0.7)))
	button.add_theme_stylebox_override("pressed", _button_style(Color(0.45, 0.25, 0.85)))
	button.pressed.connect(on_pressed)
	add_child(button)
	return button


func _button_style(background: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = background
	style.border_color = Color(0.55, 0.35, 0.9)
	style.set_border_width_all(2)
	return style
