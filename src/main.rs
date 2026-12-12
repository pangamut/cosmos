
use macroquad::prelude::*;

struct Star {
    x: f32,
    y: f32,
    size: f32,
    brightness: f32,
}

#[derive(Clone, Copy)]
enum GameScreen {
    Loading,
    SolarSystem,
}

fn create_stars() -> Vec<Star> {
    let mut stars = Vec::new();

    for _ in 0..250 {
        stars.push(Star {
            x: rand::gen_range(0.0, screen_width()),
            y: rand::gen_range(0.0, screen_height()),
            size: rand::gen_range(0.5, 2.0),
            brightness: rand::gen_range(0.3, 1.0),
        });
    }

    stars
}

fn draw_stars(stars: &[Star]) {
    for star in stars {
        draw_circle(
            star.x,
            star.y,
            star.size,
            Color::new(0.8, 0.8, 1.0, star.brightness),
        );
    }
}

fn draw_orbit(distance: f32) {
    let segments = 100;
    let mut previous = vec3(distance, 0.0, 0.0);

    for i in 1..=segments {
        let angle = i as f32 / segments as f32
            * std::f32::consts::TAU;

        let current = vec3(
            distance * angle.cos(),
            0.0,
            distance * angle.sin(),
        );

        draw_line_3d(
            previous,
            current,
            Color::new(0.35, 0.35, 0.45, 1.0),
        );

        previous = current;
    }
}

#[macroquad::main("COSMOS")]
async fn main() {
    let stars = create_stars();

    let mut screen = GameScreen::Loading;
    let mut loading_time = 0.0_f32;
    let mut universe_time = 0.0_f32;

    // CAMERA
    let mut camera_position = vec3(0.0, 20.0, 45.0);

    let mut yaw = 0.0_f32;
    let mut pitch = -0.25_f32;

    // PLANETES
    let planets = [
        (5.0, 0.35, 1.6, GRAY),
        (7.0, 0.55, 1.2, GOLD),
        (9.0, 0.65, 1.0, BLUE),
        (12.0, 0.5, 0.8, RED),
        (16.0, 1.2, 0.5, ORANGE),
        (20.0, 1.0, 0.35, YELLOW),
        (24.0, 0.8, 0.25, SKYBLUE),
        (28.0, 0.75, 0.2, DARKBLUE),
    ];

    loop {
        let delta = get_frame_time();

        clear_background(Color::new(0.01, 0.01, 0.04, 1.0));

        match screen {
            // ECRAN DE CHARGEMENT
            GameScreen::Loading => {
                loading_time += delta;

                let progress = (loading_time / 5.0).clamp(0.0, 1.0);

                draw_stars(&stars);

                set_camera(&Camera3D {
                    position: vec3(0.0, 3.0, 12.0),
                    target: vec3(0.0, 0.0, 0.0),
                    up: vec3(0.0, 1.0, 0.0),
                    ..Default::default()
                });

                let radius = 2.0 * progress;

                if radius > 0.01 {
                    draw_sphere(
                        vec3(0.0, 0.0, 0.0),
                        radius,
                        None,
                        Color::new(0.4, 0.12, 0.75, 1.0),
                    );
                }

                set_default_camera();

                let title = "COSMOS";
                let title_size = 56;

                let dimensions = measure_text(
                    title,
                    None,
                    title_size,
                    1.0,
                );

                draw_text(
                    title,
                    (screen_width() - dimensions.width) / 2.0,
                    screen_height() / 2.0 + 20.0,
                    title_size as f32,
                    WHITE,
                );

                let bar_width = screen_width() * 0.5;
                let bar_x = (screen_width() - bar_width) / 2.0;
                let bar_y = screen_height() * 0.88;

                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width,
                    3.0,
                    DARKGRAY,
                );

                draw_rectangle(
                    bar_x,
                    bar_y,
                    bar_width * progress,
                    3.0,
                    Color::new(0.55, 0.25, 0.9, 1.0),
                );

                draw_text(
                    "INITIALISATION DE L'UNIVERS...",
                    bar_x,
                    bar_y - 15.0,
                    16.0,
                    LIGHTGRAY,
                );

                if loading_time >= 5.0 {
                    screen = GameScreen::SolarSystem;
                    println!("SYSTEME SOLAIRE ACTIVE !");
                }
            }

            // EXPLORATION
            GameScreen::SolarSystem => {
                universe_time += delta;

                // ROTATION DE LA CAMERA
                let rotation_speed = 1.5 * delta;

                if is_key_down(KeyCode::Left) {
                    yaw -= rotation_speed;
                }

                if is_key_down(KeyCode::Right) {
                    yaw += rotation_speed;
                }

                if is_key_down(KeyCode::Up) {
                    pitch += rotation_speed;
                }

                if is_key_down(KeyCode::Down) {
                    pitch -= rotation_speed;
                }

                pitch = pitch.clamp(-1.4, 1.4);

                // DIRECTION DE LA CAMERA
                let forward = vec3(
                    yaw.sin() * pitch.cos(),
                    pitch.sin(),
                    -yaw.cos() * pitch.cos(),
                );

                let right = vec3(
                    yaw.cos(),
                    0.0,
                    yaw.sin(),
                );

                // VITESSE
                let movement_speed = 15.0 * delta;

                // AVANCER : Z OU W
                if is_key_down(KeyCode::Z)
                    || is_key_down(KeyCode::W)
                {
                    camera_position += forward * movement_speed;
                }

                // RECULER : S
                if is_key_down(KeyCode::S) {
                    camera_position -= forward * movement_speed;
                }

                // GAUCHE : Q OU A
                if is_key_down(KeyCode::Q)
                    || is_key_down(KeyCode::A)
                {
                    camera_position -= right * movement_speed;
                }

                // DROITE : D
                if is_key_down(KeyCode::D) {
                    camera_position += right * movement_speed;
                }

                // MONTER
                if is_key_down(KeyCode::Space) {
                    camera_position.y += movement_speed;
                }

                // DESCENDRE
                if is_key_down(KeyCode::LeftShift) {
                    camera_position.y -= movement_speed;
                }

                // CAMERA 3D
                set_camera(&Camera3D {
                    position: camera_position,
                    target: camera_position + forward,
                    up: vec3(0.0, 1.0, 0.0),
                    ..Default::default()
                });

                // ORBITES
                for (distance, _, _, _) in planets {
                    draw_orbit(distance);
                }

                // SOLEIL
                draw_sphere(
                    vec3(0.0, 0.0, 0.0),
                    2.0,
                    None,
                    YELLOW,
                );

                // PLANETES
                for (distance, size, speed, color) in planets {
                    let angle = universe_time * speed;

                    let x = distance * angle.cos();
                    let z = distance * angle.sin();

                    draw_sphere(
                        vec3(x, 0.0, z),
                        size,
                        None,
                        color,
                    );
                }

                set_default_camera();

                // INTERFACE
                draw_text(
                    "COSMOS - EXPLORATION",
                    20.0,
                    35.0,
                    25.0,
                    WHITE,
                );

                draw_text(
                    "ZQSD / WASD : DEPLACEMENT",
                    20.0,
                    65.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "FLECHES : REGARDER",
                    20.0,
                    90.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "ESPACE / SHIFT : MONTER / DESCENDRE",
                    20.0,
                    115.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "VITESSE : 15",
                    20.0,
                    140.0,
                    16.0,
                    LIGHTGRAY,
                );
            }
        }

        next_frame().await;
    }
}
