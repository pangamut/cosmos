
use macroquad::prelude::*;
use gilrs::{Axis, Gilrs};

// ==========================================
// DATA STRUCTURES
// ==========================================

struct Star {
    position: Vec3,
    size: f32,
    brightness: f32,
    color: Color,
    phase: f32,
}

struct Galaxy {
    position: Vec3,
    radius: f32,
    rotation: f32,
    color: Color,
}

struct Nebula {
    position: Vec3,
    radius: f32,
    color: Color,
}

// (orbit distance, size, orbit speed, color)
type Planet = (f32, f32, f32, Color);

#[derive(Clone, Copy, PartialEq)]
enum GameScreen {
    Loading,
    SolarSystem,
    Paused,
}

// ==========================================
// MOUSE MANAGEMENT
// ==========================================

fn release_mouse() {
    set_cursor_grab(false);
    show_mouse(true);
}

fn capture_mouse() {
    set_cursor_grab(true);
    show_mouse(false);
}

// ==========================================
// MENU BUTTON
// ==========================================

fn draw_menu_button(
    text: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> bool {

    let (mx, my) = mouse_position();

    let hovered =
        mx >= x &&
        mx <= x + width &&
        my >= y &&
        my <= y + height;

    let color = if hovered {
        Color::new(0.35, 0.18, 0.7, 1.0)
    } else {
        Color::new(0.12, 0.10, 0.22, 1.0)
    };

    draw_rectangle(
        x,
        y,
        width,
        height,
        color,
    );

    draw_rectangle_lines(
        x,
        y,
        width,
        height,
        2.0,
        Color::new(0.55, 0.35, 0.9, 1.0),
    );

    let dimensions = measure_text(
        text,
        None,
        24,
        1.0,
    );

    draw_text(
        text,
        x + (width - dimensions.width) / 2.0,
        y + height / 2.0 + 8.0,
        24.0,
        WHITE,
    );

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

// ==========================================
// LOW DETAIL SPHERES
// ==========================================

// Stars and galaxy particles are only a pixel or two on screen,
// so the default 16x16 sphere mesh is wasted work.
fn draw_small_sphere(center: Vec3, radius: f32, color: Color) {
    draw_sphere_ex(
        center,
        radius,
        None,
        color,
        DrawSphereParams {
            rings: 4,
            slices: 6,
            ..Default::default()
        },
    );
}

// ==========================================
// STARS
// ==========================================

fn create_stars() -> Vec<Star> {
    let mut stars = Vec::new();

    let colors = [
        WHITE,
        SKYBLUE,
        BLUE,
        YELLOW,
        GOLD,
        PINK,
    ];

    for _ in 0..2500 {
        stars.push(Star {
            position: vec3(
                rand::gen_range(-150.0, 150.0),
                rand::gen_range(-100.0, 100.0),
                rand::gen_range(-150.0, 150.0),
            ),
            size: rand::gen_range(0.08, 0.35),
            brightness: rand::gen_range(0.4, 1.0),
            color: colors[rand::gen_range(0, colors.len())],
            phase: rand::gen_range(0.0, 6.28),
        });
    }

    stars
}

fn draw_loading_stars(stars: &[Star]) {
    for star in stars {
        let x = (star.position.x + 150.0)
            / 300.0 * screen_width();

        let y = (star.position.y + 100.0)
            / 200.0 * screen_height();

        draw_circle(
            x,
            y,
            star.size * 5.0,
            star.color,
        );
    }
}

fn draw_space_stars(stars: &[Star], time: f32) {
    for star in stars {
        let twinkle = 0.7
            + 0.3 * (time * 2.0 + star.phase).sin();

        let brightness = star.brightness * twinkle;

        let color = Color::new(
            star.color.r * brightness,
            star.color.g * brightness,
            star.color.b * brightness,
            1.0,
        );

        draw_small_sphere(
            star.position,
            star.size,
            color,
        );
    }
}

// ==========================================
// GALAXIES
// ==========================================

fn create_galaxies() -> Vec<Galaxy> {
    vec![
        Galaxy {
            position: vec3(40.0, 15.0, -50.0),
            radius: 12.0,
            rotation: 0.3,
            color: Color::new(0.5, 0.3, 1.0, 0.8),
        },
        Galaxy {
            position: vec3(-55.0, 25.0, -90.0),
            radius: 16.0,
            rotation: 1.2,
            color: Color::new(0.2, 0.6, 1.0, 0.8),
        },
        Galaxy {
            position: vec3(70.0, -10.0, 40.0),
            radius: 10.0,
            rotation: 2.0,
            color: Color::new(1.0, 0.4, 0.7, 0.8),
        },
    ]
}

fn draw_galaxy(galaxy: &Galaxy, time: f32) {
    let arms = 4;
    let particles = 250;

    for i in 0..particles {
        let progress = i as f32 / particles as f32;

        let radius = progress * galaxy.radius;

        let arm = i % arms;

        let angle = progress * 12.0
            + arm as f32 * std::f32::consts::TAU
                / arms as f32
            + galaxy.rotation
            + time * 0.05;

        let position = galaxy.position + vec3(
            radius * angle.cos(),
            0.0,
            radius * angle.sin(),
        );

        let brightness = 1.0 - progress * 0.65;

        let color = Color::new(
            galaxy.color.r * brightness,
            galaxy.color.g * brightness,
            galaxy.color.b * brightness,
            galaxy.color.a,
        );

        draw_small_sphere(
            position,
            0.12 + brightness * 0.08,
            color,
        );
    }

    draw_sphere(
        galaxy.position,
        1.0,
        None,
        WHITE,
    );
}

// ==========================================
// NEBULAE
// ==========================================

fn create_nebulae() -> Vec<Nebula> {
    vec![
        Nebula {
            position: vec3(-30.0, 8.0, -35.0),
            radius: 9.0,
            color: Color::new(0.7, 0.1, 0.8, 0.12),
        },
        Nebula {
            position: vec3(35.0, -5.0, -20.0),
            radius: 12.0,
            color: Color::new(0.1, 0.4, 1.0, 0.12),
        },
        Nebula {
            position: vec3(-60.0, 20.0, 30.0),
            radius: 14.0,
            color: Color::new(1.0, 0.2, 0.4, 0.12),
        },
        Nebula {
            position: vec3(60.0, 15.0, -80.0),
            radius: 16.0,
            color: Color::new(0.2, 0.8, 0.7, 0.12),
        },
    ]
}

fn draw_nebula(nebula: &Nebula, time: f32) {
    for i in 0..7 {
        let progress = i as f32 / 7.0;

        let radius = nebula.radius
            * (0.4 + progress * 0.6);

        let pulse = 1.0
            + (time * 0.3 + i as f32).sin() * 0.04;

        let color = Color::new(
            nebula.color.r,
            nebula.color.g,
            nebula.color.b,
            nebula.color.a * (1.0 - progress * 0.5),
        );

        draw_sphere(
            nebula.position,
            radius * pulse,
            None,
            color,
        );
    }
}

// ==========================================
// ORBITS
// ==========================================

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

// ==========================================
// WORLD
// ==========================================

fn camera_forward(yaw: f32, pitch: f32) -> Vec3 {
    vec3(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    )
}

// Draws the whole 3D scene, then resets to the 2D camera.
// Used both while flying and behind the pause menu.
fn draw_world(
    stars: &[Star],
    galaxies: &[Galaxy],
    nebulae: &[Nebula],
    planets: &[Planet],
    camera_position: Vec3,
    forward: Vec3,
    time: f32,
) {
    set_camera(&Camera3D {
        position: camera_position,
        target: camera_position + forward,
        up: vec3(0.0, 1.0, 0.0),
        ..Default::default()
    });

    // OPAQUE OBJECTS FIRST

    // STARS
    draw_space_stars(stars, time);

    // GALAXIES
    for galaxy in galaxies {
        draw_galaxy(galaxy, time);
    }

    // ORBITS
    for &(distance, _, _, _) in planets {
        draw_orbit(distance);
    }

    // SUN
    draw_sphere(
        vec3(0.0, 0.0, 0.0),
        2.0,
        None,
        YELLOW,
    );

    // PLANETS
    for &(distance, size, speed, color) in planets {
        let angle = time * speed;

        draw_sphere(
            vec3(
                distance * angle.cos(),
                0.0,
                distance * angle.sin(),
            ),
            size,
            None,
            color,
        );
    }

    // TRANSPARENT NEBULAE LAST, FARTHEST FIRST,
    // so they don't hide what lies behind them
    let mut sorted_nebulae: Vec<&Nebula> = nebulae.iter().collect();

    sorted_nebulae.sort_by(|a, b| {
        let da = a.position.distance_squared(camera_position);
        let db = b.position.distance_squared(camera_position);
        db.total_cmp(&da)
    });

    for nebula in sorted_nebulae {
        draw_nebula(nebula, time);
    }

    set_default_camera();
}

// ==========================================
// PAUSE MENU
// ==========================================

fn draw_pause_menu(
    mouse_sensitivity: &mut f32,
) -> bool {

    let sw = screen_width();
    let sh = screen_height();

    // DARK OVERLAY
    draw_rectangle(
        0.0,
        0.0,
        sw,
        sh,
        Color::new(0.0, 0.0, 0.02, 0.75),
    );

    // TITLE
    let title = "COSMOS";

    let title_size = 60;

    let dimensions = measure_text(
        title,
        None,
        title_size,
        1.0,
    );

    draw_text(
        title,
        (sw - dimensions.width) / 2.0,
        sh * 0.19,
        title_size as f32,
        WHITE,
    );

    // SUBTITLE
    let subtitle = "GAME PAUSED";

    let subtitle_dimensions = measure_text(
        subtitle,
        None,
        22,
        1.0,
    );

    draw_text(
        subtitle,
        (sw - subtitle_dimensions.width) / 2.0,
        sh * 0.25,
        22.0,
        LIGHTGRAY,
    );

    let button_width = 300.0;
    let button_height = 55.0;

    let button_x = (sw - button_width) / 2.0;

    let mut resume = false;

    // RESUME
    if draw_menu_button(
        "RESUME",
        button_x,
        sh * 0.35,
        button_width,
        button_height,
    ) {
        resume = true;
    }

    // MOUSE SENSITIVITY
    let setting_y = sh * 0.48;

    draw_text(
        &format!(
            "MOUSE SENSITIVITY: {:.3}",
            *mouse_sensitivity
        ),
        button_x,
        setting_y,
        18.0,
        WHITE,
    );

    if draw_menu_button(
        "-",
        button_x,
        setting_y + 15.0,
        65.0,
        45.0,
    ) {
        *mouse_sensitivity =
            (*mouse_sensitivity - 0.001).clamp(0.001, 0.02);
    }

    if draw_menu_button(
        "+",
        button_x + button_width - 65.0,
        setting_y + 15.0,
        65.0,
        45.0,
    ) {
        *mouse_sensitivity =
            (*mouse_sensitivity + 0.001).clamp(0.001, 0.02);
    }

    // QUIT
    if draw_menu_button(
        "QUIT GAME",
        button_x,
        sh * 0.72,
        button_width,
        button_height,
    ) {
        std::process::exit(0);
    }

    // FOOTER
    let footer = "PRESS ESC TO RESUME";

    let footer_dimensions = measure_text(
        footer,
        None,
        16,
        1.0,
    );

    draw_text(
        footer,
        (sw - footer_dimensions.width) / 2.0,
        sh * 0.88,
        16.0,
        GRAY,
    );

    resume
}

// ==========================================
// MAIN GAME
// ==========================================

#[macroquad::main("COSMOS")]
async fn main() {

    // WORLD
    let stars = create_stars();
    let galaxies = create_galaxies();
    let nebulae = create_nebulae();

    // GAME STATE
    let mut screen = GameScreen::Loading;

    let mut loading_time = 0.0_f32;
    let mut universe_time = 0.0_f32;

    // CAMERA
    let mut camera_position = vec3(0.0, 20.0, 45.0);

    let mut yaw = 0.0_f32;
    let mut pitch = -0.25_f32;

    // MOUSE
    let mut mouse_captured = true;

    let mut mouse_sensitivity = 0.003;

    let controller_sensitivity = 2.0;

    let mut last_mouse_position = mouse_position();

    capture_mouse();

    // MOVEMENT
    let mut move_speed = 15.0_f32;

    // GAMEPAD
    let mut gilrs = Gilrs::new().ok();

    // PLANETS
    let planets: [Planet; 8] = [
        (5.0, 0.35, 1.6, GRAY),
        (7.0, 0.55, 1.2, GOLD),
        (9.0, 0.65, 1.0, BLUE),
        (12.0, 0.5, 0.8, RED),
        (16.0, 1.2, 0.5, ORANGE),
        (20.0, 1.0, 0.35, YELLOW),
        (24.0, 0.8, 0.25, SKYBLUE),
        (28.0, 0.75, 0.2, DARKBLUE),
    ];

    // ======================================
    // GAME LOOP
    // ======================================

    loop {
        let delta = get_frame_time();

        clear_background(
            Color::new(0.01, 0.01, 0.04, 1.0)
        );

        // Process gamepad events every frame, on every screen,
        // so they don't pile up while loading or paused
        if let Some(g) = gilrs.as_mut() {
            while g.next_event().is_some() {}
        }

        // ==================================
        // ESCAPE MENU TOGGLE
        // ==================================

        if screen == GameScreen::SolarSystem
            && is_key_pressed(KeyCode::Escape)
        {
            screen = GameScreen::Paused;

            mouse_captured = false;

            release_mouse();
        }
        else if screen == GameScreen::Paused
            && is_key_pressed(KeyCode::Escape)
        {
            screen = GameScreen::SolarSystem;

            mouse_captured = true;

            capture_mouse();

            last_mouse_position = mouse_position();
        }

        // ==================================
        // SCREENS
        // ==================================

        match screen {

            // ==================================
            // LOADING
            // ==================================

            GameScreen::Loading => {

                loading_time += delta;

                let progress = (loading_time / 5.0)
                    .clamp(0.0, 1.0);

                draw_loading_stars(&stars);

                set_camera(&Camera3D {
                    position: vec3(0.0, 3.0, 12.0),
                    target: vec3(0.0, 0.0, 0.0),
                    up: vec3(0.0, 1.0, 0.0),
                    ..Default::default()
                });

                if progress > 0.01 {
                    draw_sphere(
                        vec3(0.0, 0.0, 0.0),
                        2.0 * progress,
                        None,
                        Color::new(0.4, 0.12, 0.75, 1.0),
                    );
                }

                set_default_camera();

                let title = "COSMOS";

                let dimensions = measure_text(
                    title,
                    None,
                    56,
                    1.0,
                );

                draw_text(
                    title,
                    (screen_width() - dimensions.width) / 2.0,
                    screen_height() / 2.0 + 20.0,
                    56.0,
                    WHITE,
                );

                let bar_width = screen_width() * 0.5;

                let bar_x =
                    (screen_width() - bar_width) / 2.0;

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
                    "INITIALIZING THE UNIVERSE...",
                    bar_x,
                    bar_y - 15.0,
                    16.0,
                    LIGHTGRAY,
                );

                if loading_time >= 5.0 {

                    screen = GameScreen::SolarSystem;

                    capture_mouse();

                    mouse_captured = true;

                    last_mouse_position = mouse_position();

                    println!("SOLAR SYSTEM ACTIVATED!");
                }
            }

            // ==================================
            // SOLAR SYSTEM
            // ==================================

            GameScreen::SolarSystem => {

                universe_time += delta;

                // MOUSE LOOK
                let current_mouse_position = mouse_position();

                if mouse_captured {

                    let delta_x =
                        current_mouse_position.0
                        - last_mouse_position.0;

                    let delta_y =
                        current_mouse_position.1
                        - last_mouse_position.1;

                    yaw += delta_x * mouse_sensitivity;

                    pitch -= delta_y * mouse_sensitivity;

                    pitch = pitch.clamp(-1.4, 1.4);
                }

                last_mouse_position = current_mouse_position;

                // GAMEPAD
                let mut stick_x = 0.0_f32;
                let mut stick_y = 0.0_f32;

                if let Some(g) = gilrs.as_ref() {

                    if let Some((_, pad)) = g.gamepads().next() {

                        stick_x = pad.value(Axis::RightStickX);

                        stick_y = pad.value(Axis::RightStickY);
                    }
                }

                if stick_x.abs() < 0.15 {
                    stick_x = 0.0;
                }

                if stick_y.abs() < 0.15 {
                    stick_y = 0.0;
                }

                yaw += stick_x
                    * controller_sensitivity
                    * delta;

                // gilrs reports stick up as positive Y
                pitch += stick_y
                    * controller_sensitivity
                    * delta;

                pitch = pitch.clamp(-1.4, 1.4);

                // CAMERA DIRECTION
                let forward = camera_forward(yaw, pitch);

                let right = vec3(
                    yaw.cos(),
                    0.0,
                    yaw.sin(),
                );

                // SPEED
                let (_, wheel_y) = mouse_wheel();

                move_speed = (
                    move_speed + wheel_y * 2.0
                ).clamp(2.0, 80.0);

                let movement_speed = move_speed * delta;

                // MOVEMENT
                let mut direction = Vec3::ZERO;

                if is_key_down(KeyCode::Z)
                    || is_key_down(KeyCode::W)
                {
                    direction += forward;
                }

                if is_key_down(KeyCode::S) {
                    direction -= forward;
                }

                if is_key_down(KeyCode::Q)
                    || is_key_down(KeyCode::A)
                {
                    direction -= right;
                }

                if is_key_down(KeyCode::D) {
                    direction += right;
                }

                if is_key_down(KeyCode::Space) {
                    direction.y += 1.0;
                }

                if is_key_down(KeyCode::LeftShift) {
                    direction.y -= 1.0;
                }

                // Same speed in every direction, diagonals included
                camera_position +=
                    direction.normalize_or_zero() * movement_speed;

                // WORLD
                draw_world(
                    &stars,
                    &galaxies,
                    &nebulae,
                    &planets,
                    camera_position,
                    forward,
                    universe_time,
                );

                // HUD
                draw_text(
                    "COSMOS - UNIVERSE EXPLORATION",
                    20.0,
                    35.0,
                    25.0,
                    WHITE,
                );

                draw_text(
                    "WASD / ZQSD: MOVEMENT",
                    20.0,
                    65.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "MOUSE: LOOK AROUND",
                    20.0,
                    90.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "RIGHT STICK: LOOK AROUND",
                    20.0,
                    115.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "SPACE / SHIFT: UP / DOWN",
                    20.0,
                    140.0,
                    18.0,
                    LIGHTGRAY,
                );

                draw_text(
                    "ESC: PAUSE MENU",
                    20.0,
                    165.0,
                    18.0,
                    YELLOW,
                );

                draw_text(
                    "MOUSE WHEEL: CHANGE SPEED",
                    20.0,
                    190.0,
                    16.0,
                    LIGHTGRAY,
                );

                draw_text(
                    &format!("SPEED: {:.1}", move_speed),
                    20.0,
                    220.0,
                    16.0,
                    WHITE,
                );

                draw_text(
                    &format!("STARS: {}", stars.len()),
                    20.0,
                    250.0,
                    16.0,
                    SKYBLUE,
                );

                draw_text(
                    &format!("GALAXIES: {}", galaxies.len()),
                    20.0,
                    275.0,
                    16.0,
                    Color::new(0.7, 0.5, 1.0, 1.0),
                );

                draw_text(
                    &format!("NEBULAE: {}", nebulae.len()),
                    20.0,
                    300.0,
                    16.0,
                    Color::new(0.3, 0.7, 1.0, 1.0),
                );
            }

            // ==================================
            // PAUSE MENU
            // ==================================

            GameScreen::Paused => {

                // GAME WORLD STAYS FROZEN BEHIND THE MENU
                // (universe_time doesn't advance)
                // MOUSE IS FREE

                draw_world(
                    &stars,
                    &galaxies,
                    &nebulae,
                    &planets,
                    camera_position,
                    camera_forward(yaw, pitch),
                    universe_time,
                );

                let resume = draw_pause_menu(
                    &mut mouse_sensitivity,
                );

                if resume {

                    screen = GameScreen::SolarSystem;

                    mouse_captured = true;

                    capture_mouse();

                    last_mouse_position = mouse_position();
                }
            }
        }

        next_frame().await;
    }
}
