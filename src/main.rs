
use macroquad::prelude::*;

#[macroquad::main("COSMOS - Systeme solaire")]
async fn main() {
    let mut angle = 0.0_f32;

    loop {
        clear_background(BLACK);

        // Camera 3D
        set_camera(&Camera3D {
            position: vec3(0.0, 18.0, 28.0),
            target: vec3(0.0, 0.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        });

        // Soleil
        draw_sphere(vec3(0.0, 0.0, 0.0), 2.0, None, YELLOW);

        // Orbites et planetes
        let planets = [
            (4.0, 0.35, 1.5, GRAY),
            (6.0, 0.55, 1.1, GOLD),
            (8.0, 0.65, 0.8, BLUE),
            (10.0, 0.5, 0.65, RED),
            (14.0, 1.2, 0.35, ORANGE),
            (18.0, 1.0, 0.25, YELLOW),
            (22.0, 0.8, 0.18, SKYBLUE),
            (26.0, 0.75, 0.14, DARKBLUE),
        ];

        for (distance, size, speed, color) in planets {
            let orbit_angle = angle * speed;

            let x = distance * orbit_angle.cos();
            let z = distance * orbit_angle.sin();

            draw_sphere(
                vec3(x, 0.0, z),
                size,
                None,
                color
            );
        }

        // Retour a la camera 2D
        set_default_camera();

        draw_text("COSMOS - SYSTEME SOLAIRE", 20.0, 35.0, 30.0, WHITE);

        angle += get_frame_time() * 0.3;

        next_frame().await;
    }
}
