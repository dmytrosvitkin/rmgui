use crate::utils::position::Position;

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

    pub const fn get_position(&self)->Position<i32>{
        self.position
    }

    pub const fn set_position(&mut self,position:Position<i32>)->&mut Self{
        self.position=position;
        self
    }
}