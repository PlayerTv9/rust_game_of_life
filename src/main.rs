use std::time::Duration;

use bevy::{prelude::*, window::WindowResolution};

use crate::public_variables::{N_CELL, WINDOW_SIZE};

mod Game;
mod public_variables;

fn main() {
    App::new()
    .add_plugins(DefaultPlugins.set(
        WindowPlugin{
            primary_window: Some(Window{
                title: "Life".into(),
                resolution: WindowResolution::new(WINDOW_SIZE, WINDOW_SIZE),
                resizable: false,
                ..default()
            }),
            ..default()
        }
    ))
    .insert_resource(Game::Grid{entities: vec![vec![Entity::PLACEHOLDER; N_CELL]; N_CELL]})
    .insert_resource(Game::timer_change(Timer::new(Duration::from_secs_f32(2.5), TimerMode::Repeating)))
    .insert_resource(Game::ofset(0))
    .add_systems(Startup, Game::setup)
    .add_systems(Update, (Game::activate,Game::update_cursor,Game::createCursor, Game::changeState))
    .run();
}
