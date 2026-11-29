use crate::{error::{Error, Result}, helpers::point_in_aabb, ray::{Ray, RayCollisionResult, RayHit}, tile::{SimpleTile, SimpleTileConstructor, Tile}};

pub struct EmptyTile {
    position: (f32, f32), 
}

impl Tile for EmptyTile {
    fn cast_ray(&self, incoming_ray: Ray) -> Result<RayCollisionResult> {
        let aabb = (self.position, (self.position.0 + 1.0, self.position.1 + 1.0));
        if !point_in_aabb(incoming_ray.get_position(), aabb) {
            return Err(Error::RayOutOfBounds(incoming_ray));
        }
        if let Some(ray) = incoming_ray.intersection_vertical(aabb.0.0) {
            let ray_y = ray.get_position().1;
            if aabb.0.1 <= ray_y && ray_y <= aabb.1.1 {
                return Ok(RayCollisionResult::Continue(ray));
            }
        }
        if let Some(ray) = incoming_ray.intersection_vertical(aabb.1.0) {
            let ray_y = ray.get_position().1;
            if aabb.0.1 <= ray_y && ray_y <= aabb.1.1 {
                return Ok(RayCollisionResult::Continue(ray));
            }
        }
        if let Some(ray) = incoming_ray.intersection_horizontal(aabb.0.1) {
            let ray_x = ray.get_position().0;
            if aabb.0.0 <= ray_x && ray_x <= aabb.1.0 {
                return Ok(RayCollisionResult::Continue(ray));
            }
        }
        if let Some(ray) = incoming_ray.intersection_horizontal(aabb.1.1) {
            let ray_x = ray.get_position().0;
            if aabb.0.0 <= ray_x && ray_x <= aabb.1.0 {
                return Ok(RayCollisionResult::Continue(ray));
            }
        }
        return Err(Error::RayOutOfBounds(incoming_ray));
    }
}

impl SimpleTile for EmptyTile {
    fn get_position(&self) -> (f32, f32) {
        self.position
    }
}

impl SimpleTileConstructor for EmptyTile {
    fn new(position: (f32, f32), _texture: f32, _texture_count: f32) -> Self {
        Self { position }
    }
}


pub struct FullTile {
    position: (f32, f32),
    texture: f32, 
    texture_count: f32,
}

impl Tile for FullTile {
    fn cast_ray(&self, incoming_ray: Ray) -> Result<RayCollisionResult> {
        let aabb = (self.position, (self.position.0 + 1.0, self.position.1 + 1.0));
        if !point_in_aabb(incoming_ray.get_position(), aabb) {
            return Err(Error::RayOutOfBounds(incoming_ray));
        }
        let position = incoming_ray.get_position();
        let local_position = (position.0 - self.position.0, position.1 - self.position.1);
        let texture = if local_position.0 > local_position.1 {
            1.0 - ((local_position.0 + local_position.1) % 1.0)
        } else {
            (local_position.0 + local_position.1) % 1.0
        };
        Ok(RayCollisionResult::Hit(RayHit::new((position.0, position.1), (texture + self.texture) / self.texture_count)))
    }
}

impl SimpleTile for FullTile {
    fn get_position(&self) -> (f32, f32) {
        self.position
    }
}

impl SimpleTileConstructor for FullTile {
    fn new(position: (f32, f32), texture: f32, texture_count: f32) -> Self {
        Self { position, texture, texture_count }
    }
}