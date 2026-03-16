use bevy::prelude::*;

// -- Resources --

#[derive(Resource)]
struct GreetTimer(Timer);

// -- Components --

#[derive(Component)]
struct Person;

#[derive(Component)]
struct Name(String);

// -- Systems --

// fn hello_world() {
//     println!("hello world!");
// }

fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("Elaina Proctor".to_string())));
    commands.spawn((Person, Name("Renzo Hume".to_string())));
    commands.spawn((Person, Name("Zayna Nieves".to_string())));
}

// -- Query Systems --

/// First query
///
/// - iterate over every Name component for entities that also have a Person component.
/// - `Res` and `ResMut` pointers provide read and write access (respectively) to resources.
fn greet_people(time: Res<Time>, mut timer: ResMut<GreetTimer>, query: Query<&Name, With<Person>>) {
    // update our timer with the time elapsed since the last update
    // if that caused the timer to finish, we say hello to everyone
    if timer.0.tick(time.delta()).just_finished() {
        for name in &query {
            println!("hello {}!", name.0);
        }
    }
}

/// First mutable query
///
/// use a mutable reference (`&mut`) to the components we want to change
fn update_people(mut query: Query<&mut Name, With<Person>>) {
    for mut name in &mut query {
        if name.0 == "Elaina Proctor" {
            name.0 = "Elaina Hume".to_string();
            break; // We don't need to change any other names.
        }
    }
}

// -- Plugins --

pub struct HelloPlugin;

impl Plugin for HelloPlugin {
    fn build(&self, app: &mut App) {
        // add a repeating timer resource to the app
        app.insert_resource(GreetTimer(Timer::from_seconds(2.0, TimerMode::Repeating)));
        // Startup systems
        app.add_systems(Startup, add_people);
        // Update systems (run in parallel by default)
        // use `.chain()` to run systems sequentially, in the order they are added
        app.add_systems(Update, (update_people, greet_people).chain());
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(HelloPlugin)
        .run();
}
