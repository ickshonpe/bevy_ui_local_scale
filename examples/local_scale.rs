//! Shows a UI subtree that is visually zoomed while its text is rasterized at a
//! higher local scale factor.

use bevy::{input::mouse::MouseWheel, prelude::*};
use bevy_ui_local_scale::{UiLocalScale, UiLocalScalePlugin};

#[derive(Component)]
struct ZoomRoot;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, UiLocalScalePlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, zoom)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            left: px(16),
            ..default()
        },
        Text::new("Scroll to zoom. Press 1, 2, 3, 4, or 5 for fixed zoom levels."),
        TextFont {
            font_size: 16.,
            ..default()
        },
    ));

    commands
        .spawn((
            ZoomRoot,
            Node {
                width: percent(100),
                height: percent(100),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                //row_gap: px(16),
                ..default()
            },
            UiTransform::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Percent(10.)),
                    ..Default::default()
                },
                Text::new("Default text"),
                TextFont {
                    font_size: 16.,
                    ..default()
                },
                Outline {
                    color: Color::WHITE,
                    width: Val::Px(2.),
                    ..default()
                },
            ));

            parent.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Percent(10.)),
                    ..Default::default()
                },
                Text::new("Default text"),
                TextFont {
                    font_size: 16.,
                    ..default()
                },
                UiLocalScale(4.),
                UiTransform {
                    //translation: Val2::percent(-25., -25.),
                    scale: Vec2::splat(0.25),
                    ..default()
                },
                Outline {
                    color: Color::WHITE,
                    width: Val::Px(8.),
                    ..default()
                },
            ));

            parent.spawn((
                Node {
                    border_radius: BorderRadius::all(Val::Percent(10.)),
                    ..Default::default()
                },
                Text::new("Default text"),
                TextFont {
                    font_size: 16.,
                    ..default()
                },
                Outline {
                    color: Color::WHITE,
                    width: Val::Px(2.),
                    ..default()
                },
            ));
        });
}

fn zoom(
    mut root_transform: Single<&mut UiTransform, With<ZoomRoot>>,
    mut scroll: MessageReader<MouseWheel>,
    input: Res<ButtonInput<KeyCode>>,
) {
    for event in scroll.read() {
        root_transform.scale =
            (root_transform.scale * (1.0 + event.y * 0.05)).max(Vec2::splat(0.25));
    }

    let scale = if input.just_pressed(KeyCode::Digit1) {
        Some(0.5)
    } else if input.just_pressed(KeyCode::Digit2) {
        Some(1.0)
    } else if input.just_pressed(KeyCode::Digit3) {
        Some(2.0)
    } else if input.just_pressed(KeyCode::Digit4) {
        Some(3.0)
    } else if input.just_pressed(KeyCode::Digit5) {
        Some(4.0)
    } else {
        None
    };

    if let Some(scale) = scale {
        root_transform.scale = Vec2::splat(scale);
    }
}
