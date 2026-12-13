# COSMOS for Godot

A Godot 4.8 port of the Rust/macroquad version in `../src/main.rs`, with the same universe, controls and screens.

## Run

Open the `godot` folder in Godot (Import → `project.godot`) and press F5, or from the terminal:

```bash
/Applications/Godot.app/Contents/MacOS/Godot --path godot
```

## Controls

| Input | Action |
|---|---|
| W A S D (Z Q S D on AZERTY) | Move |
| Mouse / right stick | Look around |
| Space / Shift | Up / down |
| Mouse wheel | Change speed |
| Esc / Start | Pause menu |

## Layout

| File | What it does |
|---|---|
| `scripts/main.gd` | Builds the scene, input actions, loading → flying → paused |
| `scripts/universe.gd` | Stars, galaxies, nebulae, sun, planets and orbits |
| `scripts/fly_camera.gd` | Mouse, gamepad and keyboard flying |
| `scripts/loading_screen.gd` | 5-second intro |
| `scripts/hud.gd` | Controls and stats while flying |
| `scripts/pause_menu.gd` | Resume, mouse sensitivity, quit |
| `shaders/star.gdshader` | Twinkling stars |
| `scripts/palette.gd` | macroquad's colors and material helpers |

The 2,500 stars and the galaxy particles are each one `MultiMesh`, so the whole universe takes only a handful of draw calls.
