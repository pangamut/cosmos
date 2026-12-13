## Colors taken 1:1 from macroquad, so the port looks like the Rust version.
extends RefCounted

const WHITE := Color(1.00, 1.00, 1.00)
const LIGHTGRAY := Color(0.78, 0.78, 0.78)
const GRAY := Color(0.51, 0.51, 0.51)
const DARKGRAY := Color(0.31, 0.31, 0.31)
const YELLOW := Color(0.99, 0.98, 0.00)
const GOLD := Color(1.00, 0.80, 0.00)
const ORANGE := Color(1.00, 0.63, 0.00)
const PINK := Color(1.00, 0.43, 0.76)
const RED := Color(0.90, 0.16, 0.22)
const SKYBLUE := Color(0.40, 0.75, 1.00)
const BLUE := Color(0.00, 0.47, 0.95)
const DARKBLUE := Color(0.00, 0.32, 0.67)

const BACKGROUND := Color(0.01, 0.01, 0.04)
const PURPLE := Color(0.55, 0.25, 0.9)


## Unshaded material, like macroquad's flat draw_sphere.
static func flat_material(color: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = color
	if color.a < 1.0:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return material


static func sphere_mesh(radius: float, segments: int = 24, rings: int = 12) -> SphereMesh:
	var mesh := SphereMesh.new()
	mesh.radius = radius
	mesh.height = radius * 2.0
	mesh.radial_segments = segments
	mesh.rings = rings
	return mesh
