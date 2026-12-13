// Twinkling stars, drawn as one MultiMesh.
// Instance color = star color * brightness (sRGB),
// INSTANCE_CUSTOM.x = twinkle phase.
shader_type spatial;
render_mode unshaded;

// Set from universe.gd so twinkling freezes while paused.
uniform float universe_time = 0.0;

varying vec3 star_color;

vec3 srgb_to_linear(vec3 c) {
	return mix(
		c / 12.92,
		pow((c + 0.055) / 1.055, vec3(2.4)),
		step(vec3(0.04045), c)
	);
}

void vertex() {
	float twinkle = 0.7 + 0.3 * sin(universe_time * 2.0 + INSTANCE_CUSTOM.x);
	star_color = COLOR.rgb * twinkle;
}

void fragment() {
	ALBEDO = srgb_to_linear(star_color);
}
