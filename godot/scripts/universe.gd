## The 3D world: stars, galaxies, nebulae and the solar system.
## Everything moves with `universe_time`, which only advances while
## this node processes, so pausing the tree freezes the world.
extends Node3D

const Palette := preload("res://scripts/palette.gd")
const StarShader := preload("res://shaders/star.gdshader")

const STAR_COUNT := 2500
const STAR_COLORS: Array[Color] = [
	Palette.WHITE, Palette.SKYBLUE, Palette.BLUE,
	Palette.YELLOW, Palette.GOLD, Palette.PINK,
]

# position, radius, rotation, color
const GALAXIES := [
	[Vector3(40, 15, -50), 12.0, 0.3, Color(0.5, 0.3, 1.0, 0.8)],
	[Vector3(-55, 25, -90), 16.0, 1.2, Color(0.2, 0.6, 1.0, 0.8)],
	[Vector3(70, -10, 40), 10.0, 2.0, Color(1.0, 0.4, 0.7, 0.8)],
]
const GALAXY_ARMS := 4
const GALAXY_PARTICLES := 250

# position, radius, color
const NEBULAE := [
	[Vector3(-30, 8, -35), 9.0, Color(0.7, 0.1, 0.8, 0.12)],
	[Vector3(35, -5, -20), 12.0, Color(0.1, 0.4, 1.0, 0.12)],
	[Vector3(-60, 20, 30), 14.0, Color(1.0, 0.2, 0.4, 0.12)],
	[Vector3(60, 15, -80), 16.0, Color(0.2, 0.8, 0.7, 0.12)],
]
const NEBULA_LAYERS := 7

# orbit distance, size, orbit speed, color
const PLANETS := [
	[5.0, 0.35, 1.6, Palette.GRAY],
	[7.0, 0.55, 1.2, Palette.GOLD],
	[9.0, 0.65, 1.0, Palette.BLUE],
	[12.0, 0.5, 0.8, Palette.RED],
	[16.0, 1.2, 0.5, Palette.ORANGE],
	[20.0, 1.0, 0.35, Palette.YELLOW],
	[24.0, 0.8, 0.25, Palette.SKYBLUE],
	[28.0, 0.75, 0.2, Palette.DARKBLUE],
]

var universe_time := 0.0

## Star data, also used by the loading screen.
var star_positions := PackedVector3Array()
var star_sizes := PackedFloat32Array()
var star_colors := PackedColorArray()

var _star_material: ShaderMaterial
var _galaxy_nodes: Array[Node3D] = []
var _galaxy_rotations: Array[float] = []
var _nebula_layers: Array[MeshInstance3D] = []
var _nebula_layer_radii: Array[float] = []
var _planet_nodes: Array[MeshInstance3D] = []


func _ready() -> void:
	_build_stars()
	_build_galaxies()
	_build_nebulae()
	_build_solar_system()
	_update_world()


func _process(delta: float) -> void:
	universe_time += delta
	_update_world()


func _update_world() -> void:
	var t := universe_time

	_star_material.set_shader_parameter("universe_time", t)

	# Galaxies spin slowly around their own axis.
	for i in _galaxy_nodes.size():
		_galaxy_nodes[i].rotation.y = -(_galaxy_rotations[i] + t * 0.05)

	# Nebula layers breathe slightly.
	for i in _nebula_layers.size():
		var layer_index := i % NEBULA_LAYERS
		var pulse := 1.0 + sin(t * 0.3 + layer_index) * 0.04
		_nebula_layers[i].scale = Vector3.ONE * _nebula_layer_radii[i] * pulse

	# Planets orbit the sun.
	for i in _planet_nodes.size():
		var distance: float = PLANETS[i][0]
		var speed: float = PLANETS[i][2]
		var angle := t * speed
		_planet_nodes[i].position = Vector3(distance * cos(angle), 0.0, distance * sin(angle))


# ==========================================
# STARS
# ==========================================

func _build_stars() -> void:
	var rng := RandomNumberGenerator.new()
	rng.randomize()

	_star_material = ShaderMaterial.new()
	_star_material.shader = StarShader

	# Stars are a pixel or two on screen: a very coarse sphere is enough.
	var mesh := Palette.sphere_mesh(1.0, 6, 3)
	mesh.material = _star_material

	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.use_colors = true
	multimesh.use_custom_data = true
	multimesh.mesh = mesh
	multimesh.instance_count = STAR_COUNT

	for i in STAR_COUNT:
		var star_position := Vector3(
			rng.randf_range(-150.0, 150.0),
			rng.randf_range(-100.0, 100.0),
			rng.randf_range(-150.0, 150.0),
		)
		var size := rng.randf_range(0.08, 0.35)
		var brightness := rng.randf_range(0.4, 1.0)
		var color := STAR_COLORS[rng.randi() % STAR_COLORS.size()]
		var phase := rng.randf_range(0.0, TAU)

		star_positions.append(star_position)
		star_sizes.append(size)
		star_colors.append(color)

		multimesh.set_instance_transform(i, Transform3D(Basis.from_scale(Vector3.ONE * size), star_position))
		multimesh.set_instance_color(i, Color(color.r * brightness, color.g * brightness, color.b * brightness))
		multimesh.set_instance_custom_data(i, Color(phase, 0.0, 0.0, 0.0))

	var instance := MultiMeshInstance3D.new()
	instance.name = "Stars"
	instance.multimesh = multimesh
	add_child(instance)


# ==========================================
# GALAXIES
# ==========================================

func _build_galaxies() -> void:
	var particle_mesh := Palette.sphere_mesh(1.0, 6, 3)
	var particle_material := StandardMaterial3D.new()
	particle_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	particle_material.vertex_color_use_as_albedo = true
	particle_material.vertex_color_is_srgb = true
	particle_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	particle_mesh.material = particle_material

	var core_mesh := Palette.sphere_mesh(1.0)
	core_mesh.material = Palette.flat_material(Palette.WHITE)

	for data in GALAXIES:
		var galaxy_color: Color = data[3]
		var radius: float = data[1]

		var galaxy := Node3D.new()
		galaxy.name = "Galaxy"
		galaxy.position = data[0]
		add_child(galaxy)
		_galaxy_nodes.append(galaxy)
		_galaxy_rotations.append(data[2])

		# Spiral arms. The node's rotation adds the galaxy's
		# rotation and spin; the particles only hold the spiral shape.
		var multimesh := MultiMesh.new()
		multimesh.transform_format = MultiMesh.TRANSFORM_3D
		multimesh.use_colors = true
		multimesh.mesh = particle_mesh
		multimesh.instance_count = GALAXY_PARTICLES

		for i in GALAXY_PARTICLES:
			var progress := float(i) / GALAXY_PARTICLES
			var arm := i % GALAXY_ARMS
			var angle := progress * 12.0 + arm * TAU / GALAXY_ARMS
			var r := progress * radius
			var brightness := 1.0 - progress * 0.65
			var size := 0.12 + brightness * 0.08

			multimesh.set_instance_transform(i, Transform3D(
				Basis.from_scale(Vector3.ONE * size),
				Vector3(r * cos(angle), 0.0, r * sin(angle)),
			))
			multimesh.set_instance_color(i, Color(
				galaxy_color.r * brightness,
				galaxy_color.g * brightness,
				galaxy_color.b * brightness,
				galaxy_color.a,
			))

		var arms := MultiMeshInstance3D.new()
		arms.multimesh = multimesh
		galaxy.add_child(arms)

		var core := MeshInstance3D.new()
		core.mesh = core_mesh
		galaxy.add_child(core)


# ==========================================
# NEBULAE
# ==========================================

func _build_nebulae() -> void:
	var mesh := Palette.sphere_mesh(1.0)

	for data in NEBULAE:
		var nebula_color: Color = data[2]
		var radius: float = data[1]

		var nebula := Node3D.new()
		nebula.name = "Nebula"
		nebula.position = data[0]
		add_child(nebula)

		for i in NEBULA_LAYERS:
			var progress := float(i) / NEBULA_LAYERS
			var color := Color(nebula_color, nebula_color.a * (1.0 - progress * 0.5))

			var material := Palette.flat_material(color)
			# Draw inside and outside like the original, so the cloud looks thicker.
			material.cull_mode = BaseMaterial3D.CULL_DISABLED

			var layer := MeshInstance3D.new()
			layer.mesh = mesh
			layer.material_override = material
			# Godot sorts transparent objects itself; giving larger shells
			# an offset keeps the nested layers in a stable order.
			layer.sorting_offset = -radius * progress
			nebula.add_child(layer)

			_nebula_layers.append(layer)
			_nebula_layer_radii.append(radius * (0.4 + progress * 0.6))


# ==========================================
# SOLAR SYSTEM
# ==========================================

func _build_solar_system() -> void:
	var orbit_material := Palette.flat_material(Color(0.35, 0.35, 0.45))

	for data in PLANETS:
		var distance: float = data[0]

		# Orbit line
		var points := PackedVector3Array()
		for i in 101:
			var angle := float(i) / 100.0 * TAU
			points.append(Vector3(distance * cos(angle), 0.0, distance * sin(angle)))

		var arrays := []
		arrays.resize(Mesh.ARRAY_MAX)
		arrays[Mesh.ARRAY_VERTEX] = points

		var orbit_mesh := ArrayMesh.new()
		orbit_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_LINE_STRIP, arrays)
		orbit_mesh.surface_set_material(0, orbit_material)

		var orbit := MeshInstance3D.new()
		orbit.name = "Orbit"
		orbit.mesh = orbit_mesh
		add_child(orbit)

		# Planet
		var planet_mesh := Palette.sphere_mesh(data[1])
		planet_mesh.material = Palette.flat_material(data[3])

		var planet := MeshInstance3D.new()
		planet.name = "Planet"
		planet.mesh = planet_mesh
		add_child(planet)
		_planet_nodes.append(planet)

	# Sun
	var sun_mesh := Palette.sphere_mesh(2.0)
	sun_mesh.material = Palette.flat_material(Palette.YELLOW)

	var sun := MeshInstance3D.new()
	sun.name = "Sun"
	sun.mesh = sun_mesh
	add_child(sun)
