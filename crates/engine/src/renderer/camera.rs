use bevy::prelude::*;

#[derive(Component, Default)]
pub struct RayCastCamera {
    pub position: Vec2,
    pub direction: f32,
    pub fov: f32,
}