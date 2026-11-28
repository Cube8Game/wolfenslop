use bevy::{asset::embedded_asset, core_pipeline::fullscreen_material::FullscreenMaterialPlugin, prelude::*};
use raycaster::basic_tiles::FullTile;

use crate::{renderer::{RayCastCamera, RayCastShader}, tile_grid::SimpleTileGrid};

pub struct RayCasterPlugin;

impl Plugin for RayCasterPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "../assets/shaders/raycaster.wesl");

        app
            .add_plugins((
                FullscreenMaterialPlugin::<RayCastShader>::default(),
                
            ))
            .add_systems(Startup, (ray_cast_setup, world_setup))
            .add_systems(Update, update_graphics);
    }
}

fn ray_cast_setup(
    mut commands: Commands,
) {
    commands.spawn((
        Camera2d::default(),
        Transform::default(),
        RayCastShader::default(),
    ));
}

fn world_setup(
    mut commands: Commands
) {
    let mut grid = SimpleTileGrid::bordered((15, 15));
    grid.set_tile::<FullTile>((7, 7));
    commands.spawn(grid);
}

fn update_graphics(
    mut effects: Query<&mut RayCastShader>,
    camera: Single<&RayCastCamera>,
    world: Single<&SimpleTileGrid>
) {
    let distances = world.raycast(camera.position.into(), camera.direction, camera.fov);
    for mut effect in effects.iter_mut() {
        effect.rays = distances.map(|hit| {
            Vec4::new(hit.distance, hit.texture, 0.0, 0.0)
        });
    }
}