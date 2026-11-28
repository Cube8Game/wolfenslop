pub mod tile_grid;
pub mod renderer;
pub mod physics;

pub fn register_shader(app: &mut bevy::app::App) {
    bevy::asset::embedded_asset!(app, "assets/shaders/raycaster.wesl");
}