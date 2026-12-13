## COSMOS, Godot port of the Rust/macroquad version.
## Builds the scene in code and switches between
## the loading screen, flying, and the pause menu.
extends Node3D

const Palette := preload("res://scripts/palette.gd")
const Universe := preload("res://scripts/universe.gd")
const FlyCamera := preload("res://scripts/fly_camera.gd")
const LoadingScreen := preload("res://scripts/loading_screen.gd")
const Hud := preload("res://scripts/hud.gd")
const PauseMenu := preload("res://scripts/pause_menu.gd")

enum Screen { LOADING, SOLAR_SYSTEM, PAUSED }

var screen := Screen.LOADING

var universe: Universe
var camera: FlyCamera
var loading_screen: LoadingScreen
var hud: Hud
var pause_menu: PauseMenu


func _ready() -> void:
	# Main keeps running while paused so it can see Esc.
	# Children set their own process mode explicitly.
	process_mode = Node.PROCESS_MODE_ALWAYS

	_register_input_actions()
	_build_environment()

	universe = Universe.new()
	universe.name = "Universe"
	universe.process_mode = Node.PROCESS_MODE_DISABLED
	universe.visible = false
	add_child(universe)

	camera = FlyCamera.new()
	camera.name = "Camera"
	camera.process_mode = Node.PROCESS_MODE_DISABLED
	add_child(camera)

	var ui := CanvasLayer.new()
	ui.name = "UI"
	add_child(ui)

	hud = Hud.new()
	hud.name = "Hud"
	hud.process_mode = Node.PROCESS_MODE_PAUSABLE
	hud.camera = camera
	hud.star_count = Universe.STAR_COUNT
	hud.galaxy_count = Universe.GALAXIES.size()
	hud.nebula_count = Universe.NEBULAE.size()
	hud.visible = false
	ui.add_child(hud)

	pause_menu = PauseMenu.new()
	pause_menu.name = "PauseMenu"
	pause_menu.mouse_sensitivity = camera.mouse_sensitivity
	pause_menu.visible = false
	pause_menu.resume_requested.connect(_resume)
	pause_menu.sensitivity_changed.connect(func(value: float): camera.mouse_sensitivity = value)
	ui.add_child(pause_menu)

	loading_screen = LoadingScreen.new()
	loading_screen.name = "LoadingScreen"
	loading_screen.process_mode = Node.PROCESS_MODE_PAUSABLE
	loading_screen.star_positions = universe.star_positions
	loading_screen.star_sizes = universe.star_sizes
	loading_screen.star_colors = universe.star_colors
	loading_screen.finished.connect(_start_flying)
	ui.add_child(loading_screen)


func _unhandled_input(event: InputEvent) -> void:
	if not event.is_action_pressed("pause"):
		return

	match screen:
		Screen.SOLAR_SYSTEM:
			_pause()
		Screen.PAUSED:
			_resume()

	get_viewport().set_input_as_handled()


func _start_flying() -> void:
	screen = Screen.SOLAR_SYSTEM

	loading_screen.queue_free()
	loading_screen = null

	universe.visible = true
	universe.process_mode = Node.PROCESS_MODE_PAUSABLE
	camera.process_mode = Node.PROCESS_MODE_PAUSABLE
	camera.make_current()
	hud.visible = true

	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	print("SOLAR SYSTEM ACTIVATED!")


func _pause() -> void:
	screen = Screen.PAUSED
	# Universe, camera and HUD stop; the world stays visible behind the menu.
	get_tree().paused = true
	hud.visible = false
	pause_menu.visible = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _resume() -> void:
	screen = Screen.SOLAR_SYSTEM
	get_tree().paused = false
	pause_menu.visible = false
	hud.visible = true
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _build_environment() -> void:
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Palette.BACKGROUND
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	environment.tonemap_mode = Environment.TONE_MAPPER_LINEAR

	var world_environment := WorldEnvironment.new()
	world_environment.environment = environment
	add_child(world_environment)


## Input actions are registered here so the whole port stays in code.
## Keys are physical, so ZQSD on AZERTY keyboards works automatically.
func _register_input_actions() -> void:
	_add_keys("move_forward", [KEY_W])
	_add_keys("move_back", [KEY_S])
	_add_keys("move_left", [KEY_A])
	_add_keys("move_right", [KEY_D])
	_add_keys("move_up", [KEY_SPACE])
	_add_keys("move_down", [KEY_SHIFT])
	_add_keys("pause", [KEY_ESCAPE])

	_add_stick("look_left", JOY_AXIS_RIGHT_X, -1.0)
	_add_stick("look_right", JOY_AXIS_RIGHT_X, 1.0)
	_add_stick("look_up", JOY_AXIS_RIGHT_Y, -1.0)
	_add_stick("look_down", JOY_AXIS_RIGHT_Y, 1.0)

	# Start button pauses too.
	var start := InputEventJoypadButton.new()
	start.button_index = JOY_BUTTON_START
	InputMap.action_add_event("pause", start)


func _add_keys(action: StringName, keys: Array) -> void:
	if not InputMap.has_action(action):
		InputMap.add_action(action)
	for key in keys:
		var event := InputEventKey.new()
		event.physical_keycode = key
		InputMap.action_add_event(action, event)


func _add_stick(action: StringName, axis: JoyAxis, direction: float) -> void:
	if not InputMap.has_action(action):
		InputMap.add_action(action, 0.15)
	var event := InputEventJoypadMotion.new()
	event.axis = axis
	event.axis_value = direction
	InputMap.action_add_event(action, event)
