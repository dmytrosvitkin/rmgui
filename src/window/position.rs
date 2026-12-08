#[derive(Clone,Copy)]
pub struct Position<T>{
    x:T,
    y:T
}

impl<T:Copy>Position<T>{
    pub const fn new(x:T,y:T)->Self{
        Self{
            x,
            y
        }        
    }

    pub const fn get_x(&self)->T{
        self.x
    }

    pub const fn get_y(&self)->T{
        self.x
    }

    pub const fn get_x_y(&self)->[T;2]{
        [
            self.get_x(),
            self.get_y()
        ]
    }

    pub const fn set_x(&mut self,x:T)->&mut Self{
        self.x=x;
        self
    }

    pub const fn set_y(&mut self,y:T)->&mut Self{
        self.y=y;
        self
    }

    pub const fn set_x_y(&mut self,x:T,y:T)->&mut Self{
        self
            .set_x(x)
            .set_y(y)
    }
}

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