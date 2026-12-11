use crate::{Window, utils::position::Position};

#[derive(Clone,Copy)]
pub struct WindowPosition{
    position:Position<i32>
}

impl WindowPosition{
    pub const fn new(position:Position<i32>)->Self{
        Self{
            position
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            Position::new(
                0,
                0
            )
        )
    }

    pub const fn as_position(&self)->&Position<i32>{
        &self.position
    }

    pub const fn as_position_mut(&mut self)->&mut Position<i32>{
        &mut self.position
    }

    pub const fn get_position(&self)->Position<i32>{
        self.position
    }

    pub const fn set_position(&mut self,position:Position<i32>)->&mut Self{
        self.position=position;
        self
    }
}

impl Window{
    pub fn get_window_position(){}

    pub fn set_window_position(){}

    pub fn get_position(){}

    pub fn set_position(){}
}