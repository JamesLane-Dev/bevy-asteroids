use bevy::prelude::*;
use rand::Rng;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, player_movement)
        .add_systems(Update, shoot)
        .add_systems(Update, move_bullets)
        .add_systems(Update, move_asteroids)
        .add_systems(Update, bullet_asteroid_collision)
        .add_systems(Update, player_asteroid_collision)
        .run();
}

// --- Tag Component ---
// An empty struct used purley as a label
#[derive(Component)]
struct Player;

// A new component to store movement
#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}
#[derive(Component)]
struct Bullet;
#[derive(Component)]
struct ShootCooldown(f32);
#[derive(Component)]
struct Radius(f32);
#[derive(Component)]
struct Asteroid;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Spawn a 2d camera - without this you see nothing.
    commands.spawn(Camera2d);

    // Spawn the player as a triangle
    commands.spawn((
        Player, // our tag component
        Velocity { x: 0.0, y: 0.0 },
        ShootCooldown(1.0),
        Radius(15.0),
        Mesh2d(meshes.add(Triangle2d::new(
            Vec2::new(0.0, 20.0),    // tip
            Vec2::new(-14.0, -10.0), // bottom left
            Vec2::new(14.0, -10.0),  // bottom right
        ))),
        MeshMaterial2d(materials.add(Color::srgb(0.1, 0.8, 0.9))),
        Transform::from_translation(Vec3::new(0.0, -200.0, 0.0)), // position at (0.0)
    ));
    // Asteroid spawn
    let mut rng = rand::thread_rng();

    for _ in 0..6 {
        let x = rng.gen_range(-600.0_f32..600.0);
        let y = rng.gen_range(-300.0_f32..300.0);
        let vx = rng.gen_range(-1.5..1.5);
        let vy = rng.gen_range(-1.5..1.5);
        let radius = rng.gen_range(20.0..50.0);
        let player_x = 0.0;
        let player_y = -200.0;
        let dx = x - player_x;
        let dy = y - player_y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance < 150.0 {
            continue;
        }

        commands.spawn((
            Asteroid,
            Velocity { x: vx, y: vy },
            Radius(radius),
            Mesh2d(meshes.add(Circle::new(radius))),
            MeshMaterial2d(materials.add(Color::srgb(0.7, 0.7, 0.7))),
            Transform::from_translation(Vec3::new(x, y, 0.0)),
        ));
    }
}
fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>, // read keyboard state
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    // Query gives us an iterator - we use "for" to unpack it
    // There's only one player, but Bevy doesn't know that
    let Ok((mut transform, mut velocity)) = query.single_mut() else {
        return;
    };
    // Rotation - left/right arrows
    if keyboard.pressed(KeyCode::ArrowLeft) {
        transform.rotate_z(0.05); // radians per frame
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        transform.rotate_z(-0.05);
    }

    // Thrust - up arrow accelerates in the direction were facing
    if keyboard.pressed(KeyCode::ArrowUp) {
        // "up" in local space rotated to world space
        let forward = transform.rotation * Vec3::Y;
        velocity.x += forward.x * 0.05;
        velocity.y += forward.y * 0.05;
    }

    // Apply velocity to position
    transform.translation.x += velocity.x;
    transform.translation.y += velocity.y;

    // Wrap around
    if transform.translation.x > 640.0 {
        transform.translation.x = -640.0;
    }
    if transform.translation.x < -640.0 {
        transform.translation.x = 640.0;
    }
    if transform.translation.y > 360.0 {
        transform.translation.y = -360.0;
    }
    if transform.translation.y < -360.0 {
        transform.translation.y = 360.0;
    }

    // Damping - space friction so it doesn't accelerate forever
    velocity.x *= 0.98;
    velocity.y *= 0.98;
}

fn shoot(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Transform, &mut ShootCooldown), With<Player>>,
    time: Res<Time>,
) {
    // just_pressed = only triggers once per keypress, not every frame
    let Ok((player_transform, mut cooldown)) = query.single_mut() else {
        return;
    };

    // Tick the cooldown every frame
    cooldown.0 -= time.delta_secs();

    if keyboard.just_pressed(KeyCode::Space) && cooldown.0 <= 0.0 {
        let forward = player_transform.rotation * Vec3::Y;

        commands.spawn((
            Bullet,
            Radius(3.0),
            Velocity {
                x: forward.x * 12.0,
                y: forward.y * 12.0,
            },
            Mesh2d(meshes.add(Circle::new(3.0))),
            MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 0.3))),
            Transform::from_translation(player_transform.translation),
        ));
        // reset the cooldown
        cooldown.0 = 0.5;
    }
}
fn move_bullets(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &Velocity), With<Bullet>>,
) {
    for (entity, mut transform, velocity) in &mut query {
        transform.translation.x += velocity.x;
        transform.translation.y += velocity.y;

        // Despawn bullets that leave the screen
        if transform.translation.x.abs() > 700.0 || transform.translation.y.abs() > 400.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn move_asteroids(mut query: Query<(&mut Transform, &Velocity), With<Asteroid>>) {
    for (mut transform, velocity) in &mut query {
        transform.translation.x += velocity.x;
        transform.translation.y += velocity.y;

        if transform.translation.x > 640.0 {
            transform.translation.x = -640.0;
        }
        if transform.translation.x < -640.0 {
            transform.translation.x = 640.0;
        }
        if transform.translation.y > 360.0 {
            transform.translation.y = -360.0;
        }
        if transform.translation.y < -360.0 {
            transform.translation.y = 360.0;
        }
    }
}
fn bullet_asteroid_collision(
    mut commands: Commands,
    bullet_query: Query<(Entity, &Transform, &Radius), With<Bullet>>,
    asteroid_query: Query<(Entity, &Transform, &Radius), With<Asteroid>>,
) {
    for (bullet_entity, bullet_transform, bullet_radius) in &bullet_query {
        for (asteroid_entity, asteroid_transform, asteroid_radius) in &asteroid_query {
            let dx = bullet_transform.translation.x - asteroid_transform.translation.x;
            let dy = bullet_transform.translation.y - asteroid_transform.translation.y;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance < bullet_radius.0 + asteroid_radius.0 {
                commands.entity(bullet_entity).despawn();
                commands.entity(asteroid_entity).despawn();
            }
        }
    }
}
fn player_asteroid_collision(
    mut commands: Commands,
    player_query: Query<(Entity, &Transform, &Radius), With<Player>>,
    asteroid_query: Query<(Entity, &Transform, &Radius), With<Asteroid>>,
) {
    let Ok((player_entity, player_transform, player_radius)) = player_query.single() else {
        return; // no player, nothing to do
    };

    for (asteroid_entity, asteroid_transform, asteroid_radius) in &asteroid_query {
        let dx = player_transform.translation.x - asteroid_transform.translation.x;
        let dy = player_transform.translation.y - asteroid_transform.translation.y;
        let distance = (dx * dx + dy * dy).sqrt();

        if distance < player_radius.0 + asteroid_radius.0 {
            commands.entity(player_entity).despawn();
            commands.entity(asteroid_entity).despawn();
            break;
        }
    }
}
