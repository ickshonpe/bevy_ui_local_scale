# bevy_ui_local_scale

Local render scale factors for Bevy UI.

Attach `UiLocalScale` to a UI node to multiply the `ComputedUiRenderTargetInfo`
scale factor used by that node and its descendants. This lets a subtree keep
sharp rasterized text or images when it is visually enlarged with `UiTransform`.

```rust
use bevy::prelude::*;
use bevy_ui_local_scale::{UiLocalScale, UiLocalScalePlugin};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, UiLocalScalePlugin))
        .run();
}

fn spawn_text(mut commands: Commands) {
    commands.spawn((
        Text::new("Sharp when zoomed"),
        TextFont {
            font_size: 16.,
            ..default()
        },
        UiLocalScale(4.),
    ));
}
```

Nested `UiLocalScale` values multiply together. The crate updates the computed
UI render target scale after Bevy's own target propagation, so changes to
Bevy's `UiScale` resource are included before the local scale is applied.
