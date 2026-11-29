use crate::{error::Result, ray::{Ray, RayCollisionResult}, tile::{SimpleTile, SimpleTileConstructor, Tile}};

pub trait TileDefaultFallback {
    type DefaultTile: SimpleTileConstructor + Tile;
    fn cast_ray_or_fallback(&self, incoming_ray: Ray) -> Option<Result<RayCollisionResult>>;
}

impl<T: TileDefaultFallback + SimpleTile + Send + Sync + 'static> Tile for T {
    fn cast_ray(&self, incoming_ray: Ray) -> Result<RayCollisionResult> {
        if let Some(ray) = self.cast_ray_or_fallback(incoming_ray) {
            return ray;
        }
        let fallback = T::DefaultTile::new(self.get_position(), 0.0, 1.0);
        fallback.cast_ray(incoming_ray)
    }
}