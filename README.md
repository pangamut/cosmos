# cosmos

Cosmos is a universe simulation created in Rust with two libraries. You can explore the universe in a simulation. You need a powerful computer, and I don't yet know if it works on Linux, but here's what you need to do to launch it on your computer:

## 1. Install Rust
You can install Rust here:
https://rust-lang.org/tools/install/

## 2. Compile

- Install the program on your computer here:
https://github.com/piratesboys/cosmos/archive/refs/heads/main.zip
- **and extracted the file**

on windows: 

```bash
cd downloads/cosmos-main/cosmos-main
```

On Linux you also need the graphics and gamepad libraries first. For example on Ubuntu/Debian:
```bash
sudo apt install pkg-config libudev-dev libx11-dev libxi-dev libgl1-mesa-dev
```

Then compile and run the program (the first build takes a few minutes):
```bash
cargo run --release
```

Then wait for it to load and the list of how to move will be displayed on the left side of your screen.


