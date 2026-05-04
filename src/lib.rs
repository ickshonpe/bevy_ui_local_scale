use bevy::app::Plugin;
use bevy::app::PostUpdate;
use bevy::app::PropagateSet;
use bevy::ecs::component::Component;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::prelude::Deref;
use bevy::prelude::DerefMut;
use bevy::ui::ComputedUiRenderTargetInfo;
use bevy::ui::UiSystems;

/// Set a local scale factor for a UI node and its descendants.
///
/// The `ComputedRenderTargetInfo::scale_factor` of the target node and
/// its descendants will be multiplied by it recursively etc.
#[derive(Component, Copy, Clone, Deref, DerefMut)]
pub struct UiLocalScale(pub f32);

pub struct UiLocalScalePlugin;

impl Plugin for UiLocalScalePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            PostUpdate,
            update_local_ui_scale_factors
                .in_set(UiSystems::Propagate)
                .after(PropagateSet::<ComputedUiRenderTargetInfo>::default()),
        );
    }
}

pub fn update_local_ui_scale_factors() {}
