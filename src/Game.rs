use std::println;

use bevy::{input::mouse::AccumulatedMouseScroll, platform::cell, prelude::*,  state::commands};
use rand::RngExt;

use crate::public_variables::{CELL_SIZE, INITIAL_LIFE, N_CELL};


#[derive(Component)]
pub struct Cell{
    pub x: usize,
    pub y: usize,
    pub is_active: bool
}

#[derive(Resource)]
pub struct Grid{
    pub entities: Vec<Vec<Entity>>
}

#[derive(Resource)]
pub struct ofset(pub u32);

impl Grid {
    pub fn update_cell(&self, x:usize, y:usize, query: &mut Query<(&mut Cell, &mut Sprite)>,mut f: impl FnMut(&mut Cell, &mut Sprite)){
        if let Ok((mut cell, mut sprite)) = query.get_mut(self.entities[x][y]) {
            f(&mut cell, &mut sprite);
        }
    }
}

#[derive(Resource)]
pub struct timer_change(pub Timer);

#[derive(PartialEq)]
pub struct cellCoordinates {
    pub x: usize,
    pub y: usize,
}



pub fn setup(
    mut commands: Commands,
    mut grid: ResMut<Grid>
) {
    commands.spawn(Camera2d);
    let mut rng = rand::rng();
    let mut casualCoordinates:Vec<cellCoordinates> = vec![];

    for _ in 0..INITIAL_LIFE {

        let mut x = rng.random_range(0..N_CELL);
        let mut  y = rng.random_range(0..N_CELL);
        let mut c_coord = cellCoordinates{x,y};
        while casualCoordinates.contains(&c_coord) {
            x = rng.random_range(0..N_CELL);
            y = rng.random_range(0..N_CELL);
            c_coord = cellCoordinates{x,y};
        }
        casualCoordinates.push(c_coord);
    }

    for x in 0..N_CELL {
        for y in 0..N_CELL {
            let mut is_active = false;
            if casualCoordinates.contains(&cellCoordinates { x, y }) {
                is_active = true;
            }
            let posx = x as f32 * CELL_SIZE - (N_CELL as f32 * CELL_SIZE / 2.0);
            let posy = y as f32 * CELL_SIZE - (N_CELL as f32 * CELL_SIZE / 2.0);

            let parent = commands.spawn((
                Sprite{
                    color: Color::BLACK,
                    custom_size: Some(Vec2::splat(CELL_SIZE)),
                    ..default()
                },
                Transform::from_xyz(posx, posy, 0.0),

            )).id();

            commands.entity(parent).with_children(|child|{
                let entity = child.spawn((
                    Sprite{
                        color: if(is_active){Color::srgb_u8(0, 255, 0)}else {Color::WHITE},
                        custom_size: Some(Vec2::splat(CELL_SIZE - 2.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 1.0),
                    Cell{x,y,is_active}
                )).id();
                grid.entities[x][y] = entity;
            });


        }




    }

}

pub fn activate(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut cell_query: Query<(&mut Cell, &mut Sprite)>,
    grid: Res<Grid>,
    cursor_ofset: Res<ofset>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = windows.single() else { return; };
    let Ok((camera, camera_transform)) = camera_q.single() else { return; };

    if let Some(screen_pos) = window.cursor_position() {
        if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, screen_pos) {
            let offset = N_CELL as f32 * CELL_SIZE / 2.0;
            let x = ((world_pos.x + offset) / CELL_SIZE).round() as isize;
            let y = ((world_pos.y + offset) / CELL_SIZE).round() as isize;
            println!("{}:{}",x,y);



            if cursor_ofset.0 == 0 && x >= 0 && x<N_CELL as isize && y>=0 && y<N_CELL as isize {
                /*let entity = grid.entities[x as usize][y as usize];
                if let Ok((mut cell, mut sprite)) = cell_query.get_mut(entity) {
                    cell.is_active = !cell.is_active;
                    sprite.color = if cell.is_active {Color::srgb_u8(0, 255, 0)} else {Color::WHITE};
                }*/
                grid.update_cell(x as usize, y as usize, &mut cell_query, |cell, sprite|{
                    cell.is_active = !cell.is_active;
                    sprite.color = if cell.is_active {Color::srgb_u8(0, 255, 0)} else {Color::WHITE};
                });
            }else {
                for delta_y in -(cursor_ofset.0 as i32)..=cursor_ofset.0 as i32 {
                    for delta_x in -(cursor_ofset.0 as i32)..=cursor_ofset.0 as i32 {
                        let ny = y  + delta_y as isize;
                        let nx = x  + delta_x as isize;

                        if ny>=0 && ny<N_CELL as isize && nx>=0 && nx<N_CELL as isize {
                            grid.update_cell(nx as usize, ny as usize, &mut cell_query, |cell, sprite|{
                                cell.is_active = !cell.is_active;
                                sprite.color = if cell.is_active {Color::srgb_u8(0, 255, 0)} else {Color::WHITE};
                            });
                        }
                    }
                }
            }
        }
    }

}


pub fn changeState(
    time: Res<Time>,
    mut timer: ResMut<timer_change>,
    mut cell_query: Query<(&mut Cell, &mut Sprite)>,
    grid: Res<Grid>

) {
    timer.0.tick(time.delta());
    if timer.0.is_finished() {
        let mut next_states = vec![vec![false; N_CELL]; N_CELL];
        for x in 0..N_CELL  {
            for y in 0..N_CELL {
                let mut count = 0;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if dx == 0 && dy == 0{
                            continue;
                        }
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;

                        if nx>= 0 && nx<N_CELL as i32 && ny>=0 && ny<N_CELL as i32 {
                            let entity = grid.entities[nx as usize][ny as usize];
                            if let Ok((cell, _)) = cell_query.get_mut(entity) {
                                if cell.is_active{
                                    count+=1;
                                }
                            }
                        }

                    }
                }
                /*let entity = grid.entities[x][y];
                if let Ok((mut cell, mut sprite)) = cell_query.get_mut(entity) {
                        next_states[x][y] = if cell.is_active {
                            count == 2 || count == 3
                        } else {
                            count == 3
                        };


                }*/
                grid.update_cell(x as usize, y as usize, &mut cell_query, |cell, _|{

                    next_states[x][y] = if cell.is_active {count==2 || count==3} else {count==3};
                });

            }
        }

        for x in 0..N_CELL {
            for y in 0..N_CELL {
                /*let entity = grid.entities[x][y];
                    if let Ok((mut cell, mut sprite)) = cell_query.get_mut(entity){
                        cell.is_active = next_states[x][y];
                        sprite.color = if cell.is_active {
                        Color::srgb_u8(0, 255, 0)
                    } else {
                        Color::WHITE
                    };
                }*/
                grid.update_cell(x, y, &mut cell_query, |cell, sprite|{
                    cell.is_active = next_states[x][y];
                    sprite.color = if cell.is_active {Color::srgb_u8(0, 255, 0)} else {Color::WHITE};
                });
            }
        }
    }

}


pub fn update_cursor(
    mut evr_scroll: Res<AccumulatedMouseScroll>,
    mut cursor_ofset: ResMut<ofset>,

) {
    if  evr_scroll.delta.y > 0.0 && cursor_ofset.0<20{
        cursor_ofset.0 += 1;
    }else if(evr_scroll.delta.y < 0.0 && cursor_ofset.0>0){
        cursor_ofset.0 -= 1;
    }


}

pub fn createCursor(
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut cell_query: Query<(&mut Cell, &mut Sprite)>,
    grid: Res<Grid>,
    cursor_ofset: Res<ofset>,
) {
    let Ok(window) = windows.single() else {return;};
    let Ok((camera, camera_transform)) = camera_q.single() else {return;};

    for (cell, mut sprite) in cell_query.iter_mut() {
        sprite.color = if cell.is_active {
            Color::srgb_u8(0, 255, 0)
        } else {
            Color::WHITE
        };
    }

    if let Some(screen_pos) = window.cursor_position()  {
        if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, screen_pos){
           let offset = N_CELL as f32 * CELL_SIZE / 2.0;
            let x = ((world_pos.x + offset) / CELL_SIZE).round() as isize;
            let y = ((world_pos.y + offset) / CELL_SIZE).round() as isize;

            if cursor_ofset.0==0 && x>=0 && x<N_CELL as isize && y>=0 && y<N_CELL as isize {
                 grid.update_cell(x as usize, y as usize, &mut cell_query, |_, sprite|{
                    sprite.color = Color::srgb_u8(142, 142, 142);
                });
            }else {
                for delta_y in -(cursor_ofset.0 as i32)..=cursor_ofset.0 as i32 {
                    for delta_x in -(cursor_ofset.0 as i32)..=cursor_ofset.0 as i32 {
                        let ny = y  + delta_y as isize;
                        let nx = x  + delta_x as isize;

                        if ny>=0 && ny<N_CELL as isize && nx>=0 && nx<N_CELL as isize {
                            grid.update_cell(nx as usize, ny as usize, &mut cell_query, |_,sprite|{
                                sprite.color = Color::srgb_u8(142, 142, 142);
                            });
                        }
                    }
                }
            }


        }
    }

}
