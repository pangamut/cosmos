## Free-flying camera: mouse or right stick to look,
## WASD (ZQSD on AZERTY, same physical keys) to move,
## Space / Shift for up / down, mouse wheel for speed.
extends Camera3D

const PITCH_LIMIT := 1.4
const STICK_DEADZONE := 0.15

var mouse_sensitivity := 0.003
var controller_sensitivity := 2.0
var move_speed := 15.0

var yaw := 0.0
var pitch := -0.25


func _ready() -> void:
	fov = 45.0  # macroquad's default vertical field of view
	near = 0.01
	far = 10000.0
	position = Vector3(0.0, 20.0, 45.0)
	_apply_rotation()


func _unhandled_input(event: InputEvent) -> void:
	if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
		return

	if event is InputEventMouseMotion:
		yaw += event.relative.x * mouse_sensitivity
		pitch -= event.relative.y * mouse_sensitivity
		_apply_rotation()

	elif event is InputEventMouseButton and event.pressed:
		# factor > 1 for fast trackpad scrolling
		var step: float = 2.0 * (event.factor if event.factor > 0.0 else 1.0)
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			move_speed = clampf(move_speed + step, 2.0, 80.0)
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			move_speed = clampf(move_speed - step, 2.0, 80.0)


func _process(delta: float) -> void:
	# Right stick: Godot reports stick down as positive Y,
	# so "look_down" lowers the pitch, just like moving the mouse down.
	var look := Input.get_vector("look_left", "look_right", "look_up", "look_down", STICK_DEADZONE)
	yaw += look.x * controller_sensitivity * delta
	pitch -= look.y * controller_sensitivity * delta
	_apply_rotation()

	# Movement, the same speed in every direction.
	var forward := -global_basis.z
	var right := global_basis.x

	var direction := forward * Input.get_axis("move_back", "move_forward")
	direction += right * Input.get_axis("move_left", "move_right")
	direction.y += Input.get_axis("move_down", "move_up")

	position += direction.normalized() * move_speed * delta


func _apply_rotation() -> void:
	pitch = clampf(pitch, -PITCH_LIMIT, PITCH_LIMIT)
	# Godot cameras look down -Z; YXZ euler order keeps "right" level.
	rotation = Vector3(pitch, -yaw, 0.0)
