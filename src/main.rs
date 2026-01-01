use rand::Rng;
use rand::rngs::ThreadRng;
use std::collections::VecDeque;
use std::time::Duration;

use bevy::prelude::*;
use bevy_ascii_terminal::*;

const STAGE_SIZE: UVec2 = UVec2::from_array([28, 18]);
const BODY_GLYPH: char = '█';
const FOOD_GLYPH: char = '$';

#[derive(Message)]
struct Restart;

#[derive(Resource, Deref, DerefMut)]
struct TickRate(Timer);

#[derive(Component, Deref, DerefMut)]
struct Body(VecDeque<IVec2>);

#[derive(Component)]
pub struct Food {
    pos: IVec2,
}

#[derive(Default, Resource, Deref, DerefMut)]
struct FoodCount(usize);

#[derive(Component)]
struct Grow {
    turns: usize,
    pos: IVec2,
}

#[derive(Component)]
struct GameState {
    curr_dir: IVec2,
    next_dir: IVec2,
}

#[derive(Component, Deref, DerefMut)]
struct GridPosition(IVec2);

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, TerminalPlugins))
        .insert_resource(TickRate(Timer::from_seconds(0.15, TimerMode::Repeating)))
        .insert_resource(FoodCount(0))
        .add_message::<Restart>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                spawn.run_if(on_message::<Restart>),
                make_food,
                input,
                game_move,
                eat,
                grow,
                die,
            )
                .chain(),
        )
        .add_systems(PostUpdate, render)
        .run();
}

fn setup(mut commands: Commands) {
    let mut term = Terminal::new(STAGE_SIZE + 2);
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

fn spawn(mut commands: Commands, mut count: ResMut<FoodCount>, mut tick: ResMut<TickRate>) {
    let body = Body(VecDeque::from(vec![IVec2::ZERO]));
    let state = GameState {
        curr_dir: IVec2::Y,
        next_dir: IVec2::Y,
    };
    count.0 = 0;
    let grid_pos = GridPosition(IVec2::ZERO);
    commands.spawn((body, state, grid_pos));
    tick.0.set_duration(Duration::from_secs_f32(0.15));
    info!("Game Started");
}

fn input(
    input: Res<ButtonInput<KeyCode>>,
    mut q_snake: Query<&mut GameState>,
    mut restart: MessageWriter<Restart>,
) {
    let Ok(mut state) = q_snake.single_mut() else {
        if input.just_pressed(KeyCode::Space) {
            restart.write(Restart);
        }
        return;
    };
    let left = [KeyCode::KeyA, KeyCode::ArrowLeft];
    let right = [KeyCode::KeyD, KeyCode::ArrowRight];
    let up = [KeyCode::KeyW, KeyCode::ArrowUp];
    let down = [KeyCode::KeyS, KeyCode::ArrowDown];

    let hor = input.any_pressed(right) as i32 - input.any_pressed(left) as i32;
    let ver = input.any_pressed(up) as i32 - input.any_pressed(down) as i32;

    if hor == 0 && ver == 0 {
        return;
    }
    state.next_dir = [hor, if hor == 0 { ver } else { 0 }].into();
}

fn render(
    mut q_term: Query<&mut Terminal>,
    q_snake: Query<&Body, Changed<Body>>,
    q_food: Query<&Food>,
) {
    let mut term = q_term.single_mut().unwrap();

    if let Ok(body) = q_snake.single() {
        term.clear();
        let body = &body.0;
        for pos in body.iter() {
            let pos = *pos + STAGE_SIZE.as_ivec2() / 2;
            term.put_char(pos, BODY_GLYPH);
        }
        for food in &q_food {
            let pos = food.pos + STAGE_SIZE.as_ivec2() / 2;
            term.put_char(pos, FOOD_GLYPH);
        }
    }
}

fn game_move(
    mut q_snake: Query<(&mut Body, &mut GameState, &mut GridPosition)>,
    time: Res<Time>,
    mut tick: ResMut<TickRate>,
) {
    tick.tick(time.delta());
    if tick.is_finished() {
        tick.reset();
        let boundary = STAGE_SIZE.as_ivec2() / 2;
        let canvas_size = STAGE_SIZE.as_ivec2();
        for (mut body, mut state, mut pos) in &mut q_snake {
            if state.next_dir != -state.curr_dir {
                state.curr_dir = state.next_dir;
            }
            let mut next = body.front().unwrap() + state.curr_dir;
            // toroidal behavior
            next.x = (next.x + boundary.x).rem_euclid(canvas_size.x) - boundary.x;
            next.y = (next.y + boundary.y).rem_euclid(canvas_size.y) - boundary.y;
            body.push_front(next);
            body.pop_back();
            *pos = GridPosition(next);
        }
    }
}

// Make food if there is none present.
fn make_food(mut commands: Commands, q_food: Query<&Food>, q_body: Query<&Body>) {
    let mut rng = ThreadRng::default();
    if q_food.is_empty()
        && let Ok(body) = q_body.single()
    {
        let body = &body.0;
        let size = STAGE_SIZE.as_ivec2();
        loop {
            let x = rng.random_range(0..size.x);
            let y = rng.random_range(0..size.y);
            let pos = IVec2::new(x, y) - size / 2;
            if body.contains(&pos) {
                continue;
            }
            commands.spawn(Food { pos });
            break;
        }
    }
}

fn eat(
    q_food: Query<(Entity, &Food)>,
    q_snake: Query<(&Body, &GridPosition), Changed<GridPosition>>,
    mut commands: Commands,
    mut count: ResMut<FoodCount>,
    mut tick: ResMut<TickRate>,
) {
    for (body, pos) in &q_snake {
        for (e_food, food) in &q_food {
            if pos.0 == food.pos {
                count.0 += 1;
                commands.entity(e_food).despawn();
                commands.spawn(Grow {
                    turns: count.0,
                    pos: *body.0.back().unwrap(),
                });
                let mut dur = tick.duration().as_secs_f32();
                dur = (dur - 0.01).max(0.05);
                tick.set_duration(Duration::from_secs_f32(dur));
            }
        }
    }
}

fn grow(
    mut q_grow: Query<(Entity, &mut Grow)>,
    mut q_snake: Query<(&mut Body, &GridPosition), Changed<GridPosition>>,
    mut commands: Commands,
    count: Res<FoodCount>,
) {
    if q_snake.is_empty() {
        return;
    }
    let mut body = q_snake.single_mut().unwrap().0;
    for (entity, mut grow) in &mut q_grow {
        if grow.turns <= count.0 {
            body.0.push_back(grow.pos);
        }

        grow.turns -= 1;

        if grow.turns == 0 {
            commands.entity(entity).despawn();
        }
    }
}

fn die(
    q_snake: Query<(Entity, &GridPosition, &Body), Changed<GridPosition>>,
    q_food: Query<Entity, With<Food>>,
    mut q_term: Query<&mut Terminal>,
    score: Res<FoodCount>,
    mut commands: Commands,
) {
    let mut game_over = |entity| {
        commands.entity(entity).despawn();
        q_food.iter().for_each(|e| commands.entity(e).despawn());
        let mut term = q_term.single_mut().unwrap();
        term.clear();
        term.put_string(
            [0, 2].pivot(Pivot::Center),
            "Game Over!\nPress Space to restart".fg(color::RED),
        );
        term.put_string([0, 0].pivot(Pivot::Center), format!("Score: {:?}", score.0));
    };

    if let Ok((entity, position, body)) = q_snake.single() {
        if body.len() <= 2 {
            return;
        }
        for p in body.0.iter().skip(1) {
            if *p == position.0 {
                game_over(entity);
                return;
            }
        }
    }
}
