use bevy::color::palettes::tailwind;
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

// use super::bullet::throw_bullet;
// use super::minimap::{spawn_minimap, update_minimap};
// use super::player::{move_player, spawn_view_model, Player};
// use super::world::{spawn_lights, spawn_world_model};

/// Used implicitly by all entities without a `RenderLayers` component.
/// Our world model camera and all objects other than the player are on this layer.
/// The light source belongs to both layers.
pub const DEFAULT_RENDER_LAYER: usize = 0;

/// Used by the view model camera and the player's arm.
/// The light source belongs to both layers.
pub const VIEW_MODEL_RENDER_LAYER: usize = 1;

pub fn spawn_text(mut commands: Commands) {
    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                concat!(
                    "Move the camera with your mouse.\n",
                    "Pres Space to toggle cursor visibility and lock.\n",
                    "Use ZQSD to move the player.\n",
                    "Use the mouse to aim and left click to shoot.",
                ),
                TextStyle {
                    font_size: 10.0,
                    ..default()
                },
            ));
        });
}

pub fn toggle_cursor(mut windows: Query<&mut Window>, input: Res<ButtonInput<KeyCode>>) {
    if input.just_pressed(KeyCode::Space) {
        let mut window = windows.single_mut();
        window.cursor.visible = !window.cursor.visible;
        window.cursor.grab_mode = match window.cursor.grab_mode {
            CursorGrabMode::None => CursorGrabMode::Locked,
            CursorGrabMode::Locked | CursorGrabMode::Confined => CursorGrabMode::None,
        };
    }
}

#[derive(Default, Resource)]
pub struct DeathMessageDisplayed(pub bool);

pub fn display_death_message(
    mut commands: Commands,
    mut death_message_displayed: ResMut<DeathMessageDisplayed>,
) {
    if !death_message_displayed.0 {
        commands
            .spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(40.0),
                    top: Val::Percent(50.0),
                    ..default()
                },
                ..default()
            })
            .with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "You died",
                    TextStyle {
                        font_size: 50.0,
                        color: Color::from(tailwind::RED_500),
                        ..default()
                    },
                ));
            });
        death_message_displayed.0 = true;
    }
}

#[derive(Default, Resource)]
pub struct WinMessageDisplayed(pub bool);

pub fn display_win_message(
    mut commands: Commands,
    mut win_message_displayed: ResMut<WinMessageDisplayed>,
) {
    if !win_message_displayed.0 {
        commands
            .spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(40.0),
                    top: Val::Percent(50.0),
                    ..default()
                },
                ..default()
            })
            .with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "You Win",
                    TextStyle {
                        font_size: 50.0,
                        color: Color::from(tailwind::YELLOW_500),
                        ..default()
                    },
                ));
            });
        win_message_displayed.0 = true;
    }
}
