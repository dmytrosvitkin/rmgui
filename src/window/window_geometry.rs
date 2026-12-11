use crate::Window;

use super::WindowPosition;
use super::WindowSize;

#[derive(Clone,Copy)]
pub struct WindowGeometry{
    window_size:WindowSize,
    window_position:WindowPosition
}

impl WindowGeometry{
    pub const fn new(window_size:WindowSize,window_position:WindowPosition)->Self{
        Self{
            window_size,
            window_position
        }
    }

    pub const fn new_default()->Self{
        Self::new(
            WindowSize::new_default(),
            WindowPosition::new_default()
        )
    }

    pub const fn as_window_size(&self)->&WindowSize{
        &self.window_size
    }

    pub const fn as_window_position(&self)->&WindowSize{
        &self.window_size
    }

    pub const fn as_window_size_mut(&mut self)->&mut WindowSize{
        &mut self.window_size
    }

    pub const fn as_window_position_mut(&mut self)->&mut WindowPosition{
        &mut self.window_position
    }

    pub const fn get_window_size(&self)->WindowSize{
        self.window_size
    }

    pub const fn get_window_position(&self)->WindowPosition{
        self.window_position
    }

    pub const fn set_window_size(&mut self,window_size:WindowSize)->&mut Self{
        self.window_size=window_size;
        self
    }

    pub const fn set_window_position(&mut self,window_position:WindowPosition)->&mut Self{
        self.window_position=window_position;
        self
    }
}

impl Window{
    pub fn get_window_geometry(){}

    pub fn set_window_geometry(){}
}