use crate::{error::{Error, Result}, helpers::point_in_aabb, ray::{Ray, RayCollisionResult, RayHit}, tile::{SimpleTile, SimpleTileConstructor, Tile}, tile_traits::TileDefaultFallback};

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

fn intersection_line_circle(gradient: f32, y_intercept: f32) -> Option<((f32, f32), (f32, f32))> {
    // I forgot how I got these equations lmao
    let a = 2.0 * gradient * y_intercept;
    let discriminant = y_intercept * (1.0 - y_intercept) + (gradient - a) * 0.5;
    if discriminant < 0.0 {
        return None;
    }
    let b = gradient - a + 1.0;
    let c = 1.0 / (2.0 + 2.0 * gradient * gradient);
    let double_discriminant_sqrt = 2.0 * discriminant.sqrt();
    let minimum_x = (b - double_discriminant_sqrt) * c;
    let maximum_x = (b + double_discriminant_sqrt) * c;
    let minimum_y = gradient * minimum_x + y_intercept;
    let maximum_y = gradient * maximum_x + y_intercept;
    Some(((minimum_x, minimum_y), (maximum_x, maximum_y)))
}

pub struct CircleTile {
    position: (f32, f32),
    texture: f32,
    texture_count: f32,
}

impl TileDefaultFallback for CircleTile {
    type DefaultTile = EmptyTile;

    fn cast_ray_or_fallback(&self, incoming_ray: Ray) -> Option<Result<RayCollisionResult>> {
        let local_position = (
            incoming_ray.get_position().0 - self.get_position().0,
            incoming_ray.get_position().1 - self.get_position().1
        );
        if !point_in_aabb(local_position, ((0.0, 0.0), (1.0, 1.0))) {
            return Some(Err(Error::RayOutOfBounds(incoming_ray)));
        }
        let distance_from_center_squared = 
            local_position.0 * (1.0 - local_position.0) + 
            local_position.1 * (1.0 - local_position.1);
        if distance_from_center_squared >= 0.25 {
            return Some(FullTile::new(self.position, self.texture, self.texture_count).cast_ray(incoming_ray));
        }
        let gradient = incoming_ray.get_gradient();

        if gradient.is_infinite() {
            if let Some(((minimum_y, minimum_x), (maximum_y, maximum_x))) = intersection_line_circle(0.0, local_position.0) { // Coordinates effectively swizzled
                let minimum = (minimum_x, minimum_y);
                let maximum = (maximum_x, maximum_y);
                return Some(FullTile::new(self.position, self.texture, self.texture_count).cast_ray(
                    Ray::from_vector(incoming_ray.get_direction_vector(), 
                        {
                            let intersection = if (local_position.1 - minimum.1).abs() < (local_position.1 - maximum.1).abs() {
                                (minimum.0 + self.position.0, minimum.1 + self.position.1)
                            } else {
                                (maximum.0 + self.position.0, maximum.1 + self.position.1)
                            };
                            let direction = incoming_ray.get_direction_vector();
                            let position = incoming_ray.get_position();
                            let dx = intersection.0 - position.0;
                            let dy = intersection.1 - position.1;
                            if dx * direction.0 + dy * direction.1 < 0.0 {
                                return None;
                            } else {
                                intersection
                            }
                        }
                    )
                ));
            }
        }

        let y_intercept = local_position.1 - local_position.0 * gradient;
        if let Some((minimum, maximum)) = intersection_line_circle(gradient, y_intercept) {
            return Some(FullTile::new(self.position, self.texture, self.texture_count).cast_ray(
                Ray::from_vector(incoming_ray.get_direction_vector(),     
                    {
                        let intersection = if (local_position.0 - minimum.0).abs() < (local_position.0 - maximum.0).abs() {
                            (minimum.0 + self.position.0, minimum.1 + self.position.1)
                        } else {
                            (maximum.0 + self.position.0, maximum.1 + self.position.1)
                        };
                        let direction = incoming_ray.get_direction_vector();
                        let position = incoming_ray.get_position();
                        let dx = intersection.0 - position.0;
                        let dy = intersection.1 - position.1;
                        if dx * direction.0 + dy * direction.1 < 0.0 {
                            return None;
                        } else {
                            intersection
                        }
                    }
                )
            ));
        }
        None
    }
}

impl SimpleTile for CircleTile {
    fn get_position(&self) -> (f32, f32) {
        self.position
    }
}

impl SimpleTileConstructor for CircleTile {
    fn new(position: (f32, f32), texture: f32, texture_count: f32) -> Self {
        Self { position, texture, texture_count }
    }
}