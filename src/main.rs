use bevy::prelude::*;
use bevy_ascii_terminal::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, TerminalPlugins))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut term = Terminal::new([30, 20]);
    term.put_string([0, 2].pivot(Pivot::Center), "ASCII SNAKE".fg(color::BLUE));
    term.put_string(
        [0, 1].pivot(Pivot::Center),
        "Press any key to start".fg(color::BLUE),
    );
    term.put_string(
        [0, 0].pivot(Pivot::Center),
        "Use WASD to move".fg(color::BLUE),
    );

    commands.spawn((term, TerminalBorder::single_line()));
    commands.spawn(TerminalCamera::new());
}
