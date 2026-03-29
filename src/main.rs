use bevy::prelude::*;

const GRID_W: i32 = 16;
const GRID_H: i32 = 16;
const CELL: f32 = 20.0;
const MOVE_SEC: f32 = 0.18;

#[derive(Component)]
struct SnakeSegment;

#[derive(Component)]
struct FoodSprite;

#[derive(Resource, Default)]
struct SnakeState {
    snake: Vec<IVec2>,
    dir: IVec2,
    next_dir: IVec2,
    food: IVec2,
    tick: f32,
    game_over: bool,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "bevy-snake-demo".into(),
                resolution: (640., 640.).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<SnakeState>()
        .add_systems(Startup, setup_camera)
        .add_systems(Update, (keyboard_input, tick_snake, sync_sprites))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}

fn grid_to_world(p: IVec2) -> Vec3 {
    let ox = -(GRID_W - 1) as f32 * CELL * 0.5;
    let oy = (GRID_H - 1) as f32 * CELL * 0.5;
    Vec3::new(
        ox + p.x as f32 * CELL,
        oy - p.y as f32 * CELL,
        0.0,
    )
}

fn keyboard_input(mut state: ResMut<SnakeState>, input: Res<ButtonInput<KeyCode>>) {
    if state.game_over {
        if input.just_pressed(KeyCode::Space) {
            reset_state(&mut state);
        }
        return;
    }
    if input.just_pressed(KeyCode::ArrowUp) || input.just_pressed(KeyCode::KeyW) {
        if state.dir != IVec2::new(0, 1) {
            state.next_dir = IVec2::new(0, -1);
        }
    }
    if input.just_pressed(KeyCode::ArrowDown) || input.just_pressed(KeyCode::KeyS) {
        if state.dir != IVec2::new(0, -1) {
            state.next_dir = IVec2::new(0, 1);
        }
    }
    if input.just_pressed(KeyCode::ArrowLeft) || input.just_pressed(KeyCode::KeyA) {
        if state.dir != IVec2::new(1, 0) {
            state.next_dir = IVec2::new(-1, 0);
        }
    }
    if input.just_pressed(KeyCode::ArrowRight) || input.just_pressed(KeyCode::KeyD) {
        if state.dir != IVec2::new(-1, 0) {
            state.next_dir = IVec2::new(1, 0);
        }
    }
}

fn reset_state(state: &mut SnakeState) {
    let cx = GRID_W / 2;
    let cy = GRID_H / 2;
    state.snake = vec![
        IVec2::new(cx, cy),
        IVec2::new(cx - 1, cy),
        IVec2::new(cx - 2, cy),
    ];
    state.dir = IVec2::new(1, 0);
    state.next_dir = IVec2::new(1, 0);
    state.tick = 0.0;
    state.game_over = false;
    spawn_food(state);
}

fn spawn_food(state: &mut SnakeState) {
    use rand::Rng;
    let mut used = std::collections::HashSet::new();
    for &c in &state.snake {
        used.insert(c);
    }
    let mut free = Vec::new();
    for x in 0..GRID_W {
        for y in 0..GRID_H {
            let p = IVec2::new(x, y);
            if !used.contains(&p) {
                free.push(p);
            }
        }
    }
    if free.is_empty() {
        state.game_over = true;
        return;
    }
    let idx = rand::thread_rng().gen_range(0..free.len());
    state.food = free[idx];
}

fn tick_snake(mut state: ResMut<SnakeState>, time: Res<Time>) {
    if state.game_over {
        return;
    }
    if state.snake.is_empty() {
        reset_state(&mut state);
        return;
    }
    state.tick += time.delta_seconds();
    if state.tick < MOVE_SEC {
        return;
    }
    state.tick = 0.0;
    state.dir = state.next_dir;

    let head = state.snake[0];
    let new_head = head + state.dir;

    if new_head.x < 0 || new_head.x >= GRID_W || new_head.y < 0 || new_head.y >= GRID_H {
        state.game_over = true;
        return;
    }
    for i in 0..state.snake.len().saturating_sub(1) {
        if state.snake[i] == new_head {
            state.game_over = true;
            return;
        }
    }

    let eat = new_head == state.food;
    state.snake.insert(0, new_head);
    if eat {
        spawn_food(&mut state);
    } else {
        state.snake.pop();
    }
}

fn sync_sprites(
    mut commands: Commands,
    state: Res<SnakeState>,
    seg_q: Query<Entity, With<SnakeSegment>>,
    food_q: Query<Entity, With<FoodSprite>>,
) {
    for e in seg_q.iter() {
        commands.entity(e).despawn();
    }
    for e in food_q.iter() {
        commands.entity(e).despawn();
    }

    if state.snake.is_empty() {
        return;
    }

    let s = CELL * 0.92;

    for (i, &pos) in state.snake.iter().enumerate() {
        let color = if i == 0 {
            Color::srgb(0.2, 1.0, 0.3)
        } else {
            Color::srgb(0.2, 0.65, 0.25)
        };
        commands.spawn((
            SnakeSegment,
            SpriteBundle {
                sprite: Sprite {
                    color,
                    custom_size: Some(Vec2::splat(s)),
                    ..default()
                },
                transform: Transform::from_translation(grid_to_world(pos)),
                ..default()
            },
        ));
    }

    if !state.game_over {
        commands.spawn((
            FoodSprite,
            SpriteBundle {
                sprite: Sprite {
                    color: Color::srgb(1.0, 0.25, 0.2),
                    custom_size: Some(Vec2::splat(s)),
                    ..default()
                },
                transform: Transform::from_translation(grid_to_world(state.food)),
                ..default()
            },
        ));
    }
}
