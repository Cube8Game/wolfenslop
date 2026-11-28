use bevy::math::Vec2;
use raycaster::ray::Ray;

use crate::tile_grid::SimpleTileGrid;
use bevy::prelude::*;

#[derive(Component, Default)]
pub struct PhysicsBody {
    position: Vec2,
    pub velocity: Vec2,
}

impl PhysicsBody {
    pub fn from_position(position: Vec2) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }
}

impl PhysicsBody {
    pub fn get_position(&self) -> &Vec2 {
        &self.position
    }
}

impl PhysicsBody {
    pub fn move_and_slide(&mut self, level: &SimpleTileGrid) {
        move_and_slide_axis(false, &mut self.position, &self.velocity.x, level);
        move_and_slide_axis(true, &mut self.position, &self.velocity.y, level);
    }
}

fn move_and_slide_axis(y_axis: bool, position: &mut Vec2, velocity: &f32, level: &SimpleTileGrid) {
    if *velocity == 0.0 {
        return;
    }
    let direction = if y_axis {(0.0, *velocity)} else {(*velocity, 0.0)};
    let value = if y_axis {position.y} else {position.x};
    let ray_hit = level.cast_ray(
        Ray::from_vector(direction, (position.x, position.y)),
        256 // TODO: Lower max_tiles as it is likely excessive
    );
    let delta_max = if y_axis {ray_hit.position.1} else {ray_hit.position.0} - value;
    let delta = if velocity.abs() > (delta_max.abs() - 0.01) {(delta_max.abs() - 0.01) * delta_max.signum()} else {*velocity};

    if y_axis {
        position.y += delta;
    } else {
        position.x += delta;
    }
}