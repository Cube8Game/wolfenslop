use bevy::{core_pipeline::{Core2d, Core2dSystems, fullscreen_material::FullscreenMaterial, tonemapping}, ecs::schedule::ScheduleLabel, prelude::*, render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType}};

const HORIZONTAL_RESOLUTION: usize = 1024;

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType)]
#[extract_app(RenderApp)]
pub struct RayCastShader {
    pub rays: [Vec4; HORIZONTAL_RESOLUTION],
}

impl Default for RayCastShader {
    fn default() -> Self {
        Self {
            rays: [Vec4::new(1.0, 0.5, 0.0, 0.0); HORIZONTAL_RESOLUTION], // TODO: Get texture UV from world
        }
    }
}

impl FullscreenMaterial for RayCastShader {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "embedded://engine/assets/shaders/raycaster.wesl".into()
    }

    fn schedule() -> impl ScheduleLabel + Clone {
        Core2d
    }
    
    fn schedule_configs(system: bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem>) -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem> {
        system
            .in_set(Core2dSystems::PostProcess)
            .before(tonemapping::tonemapping)
    }
}