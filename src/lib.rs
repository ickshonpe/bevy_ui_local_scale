//! Local raster scale factors for Bevy UI.
//!
//! Add [`UiLocalScalePlugin`] and attach [`UiLocalScale`] to a UI node to
//! multiply the render target scale factor used by that node and its
//! descendants. This is useful when a subtree is visually scaled up with
//! [`UiTransform`](bevy_ui::UiTransform), but text and images should still be
//! rasterized sharply.

use bevy_app::{Plugin, PostUpdate, PropagateSet};
use bevy_ecs::{
    component::Component, entity::Entity, query::With, schedule::IntoScheduleConfigs,
    system::Commands,
};
use bevy_reflect::Struct;
use bevy_ui::{ComputedUiRenderTargetInfo, Node, UiSystems, experimental::UiChildren};

const SCALE_EPSILON: f32 = 1e-5;

/// Set a local scale factor for a UI node and its descendants.
///
/// The node's [`ComputedUiRenderTargetInfo::scale_factor`] and the scale
/// factors of its descendants are multiplied by this value after Bevy updates
/// UI target information. Nested [`UiLocalScale`] components multiply together.
#[derive(Component, Copy, Clone, Debug)]
pub struct UiLocalScale(pub f32);

#[derive(Component, Copy, Clone, Debug)]
struct UiScaleFactor {
    factor: f32,
    base_scale_factor: f32,
    scale_factor: f32,
}

/// Updates UI render target scale factors for nodes with [`UiLocalScale`].
pub struct UiLocalScalePlugin;

impl Plugin for UiLocalScalePlugin {
    fn build(&self, app: &mut bevy_app::App) {
        app.add_systems(
            PostUpdate,
            update_local_ui_scale_factors
                .in_set(UiSystems::Propagate)
                .after(PropagateSet::<ComputedUiRenderTargetInfo>::default()),
        );
    }
}

fn update_local_ui_scale_factors(
    mut commands: Commands,
    ui_children: UiChildren,
    scaled_nodes: bevy_ecs::system::Query<(Entity, &UiLocalScale), With<Node>>,
    tracked_nodes: bevy_ecs::system::Query<(Entity, &UiScaleFactor), With<Node>>,
    mut target_info: bevy_ecs::system::Query<(
        &mut ComputedUiRenderTargetInfo,
        Option<&UiScaleFactor>,
    )>,
) {
    let mut scale_factors = Vec::<(Entity, f32)>::new();

    for (entity, scale) in &scaled_nodes {
        let factor = scale.0;
        if factor == 1.0 {
            continue;
        }

        let mut stack = vec![entity];
        while let Some(entity) = stack.pop() {
            if let Some((_, scale_factor)) = scale_factors
                .iter_mut()
                .find(|(scaled_entity, _)| *scaled_entity == entity)
            {
                *scale_factor *= factor;
            } else {
                scale_factors.push((entity, factor));
            }
            stack.extend(ui_children.iter_ui_children(entity));
        }
    }

    for (entity, factor) in scale_factors.iter().copied() {
        let Ok((mut info, old_factor)) = target_info.get_mut(entity) else {
            continue;
        };

        let base_scale_factor = base_scale_factor(&info, old_factor);
        let scale_factor = base_scale_factor * factor;
        let update_tracker = old_factor.is_none_or(|old_factor| {
            (old_factor.factor - factor).abs() > SCALE_EPSILON
                || (old_factor.base_scale_factor - base_scale_factor).abs() > SCALE_EPSILON
                || (old_factor.scale_factor - scale_factor).abs() > SCALE_EPSILON
        });

        if set_scale_factor(&mut info, scale_factor) || update_tracker {
            commands.entity(entity).try_insert(UiScaleFactor {
                factor,
                base_scale_factor,
                scale_factor,
            });
        }
    }

    for (entity, old_factor) in &tracked_nodes {
        if scale_factors
            .iter()
            .any(|(scaled_entity, _)| *scaled_entity == entity)
        {
            continue;
        }

        let Ok((mut info, _)) = target_info.get_mut(entity) else {
            continue;
        };

        let base_scale_factor = base_scale_factor(&info, Some(old_factor));
        set_scale_factor(&mut info, base_scale_factor);
        commands.entity(entity).try_remove::<UiScaleFactor>();
    }
}

fn base_scale_factor(
    info: &ComputedUiRenderTargetInfo,
    local_factor: Option<&UiScaleFactor>,
) -> f32 {
    let Some(local_factor) = local_factor else {
        return info.scale_factor();
    };

    if (info.scale_factor() - local_factor.scale_factor).abs() <= SCALE_EPSILON {
        local_factor.base_scale_factor
    } else {
        info.scale_factor()
    }
}

fn set_scale_factor(info: &mut ComputedUiRenderTargetInfo, value: f32) -> bool {
    if (info.scale_factor() - value).abs() <= SCALE_EPSILON {
        return false;
    }

    let Some(scale_factor) = info
        .field_mut("scale_factor")
        .and_then(|field| field.try_downcast_mut::<f32>())
    else {
        return false;
    };

    *scale_factor = value;
    true
}
