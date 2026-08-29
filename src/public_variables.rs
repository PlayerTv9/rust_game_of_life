pub const WINDOW_SIZE:u32 = 700;

pub const CELL_SIZE:f32 = 20.0;
pub const N_CELL:usize = WINDOW_SIZE as usize  / CELL_SIZE as usize;

pub const INITIAL_LIFE:usize = ((WINDOW_SIZE as f32*WINDOW_SIZE as f32)/(CELL_SIZE*CELL_SIZE)/100.0*10.0) as usize;
