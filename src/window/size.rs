#[derive(Clone,Copy)]
pub struct Size<T>{
    width:T,
    height:T
}

impl<T:Copy>Size<T>{
    pub const fn new(width:T,height:T)->Self{
        Self{
            width,
            height
        }
    }

    pub const fn get_width(&self)->T{
        self.width
    }

    pub const fn get_height(&self)->T{
        self.height
    }

    pub const fn get_width_height(&self)->[T;2]{
        [
            self.get_width(),
            self.get_height()
        ]
    }

    pub const fn set_width(&mut self,width:T)->&mut Self{
        self.width=width;
        self
    }

    pub const fn set_height(&mut self,height:T)->&mut Self{
        self.height=height;
        self
    }

    pub const fn set_width_height(&mut self,width:T,height:T)->&mut Self{
        self
            .set_width(width)
            .set_height(height)
    }
}

impl <T:Copy+Ord>Size<T>{
    fn min_bound(&mut self,min_bound:Size<T>)->&mut Self{
        self.set_width_height(
            self.get_width().max(min_bound.get_width()),
            self.get_height().max(min_bound.get_height())
        )
    }

    fn max_bound(&mut self,max_bound:Size<T>)->&mut Self{
        self.set_width_height(
            self.get_width().min(max_bound.get_width()),
            self.get_height().min(max_bound.get_height())
        )
    }
}

#[derive(Clone,Copy)]
pub struct WindowSizes{
    size:Size<u32>,
    min_size:Size<u32>,
    max_size:Size<u32>
}

impl WindowSizes{
    pub const fn new(size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>)->Self{
        Self{
            size,
            min_size,
            max_size
        }
    }

    pub const fn get_size(&self)->Size<u32>{
        self.size
    }

    pub const fn get_min_size(&self)->Size<u32>{
        self.min_size
    }

    pub const fn get_max_size(&self)->Size<u32>{
        self.max_size
    }

    pub const fn get_all_sizes(&self)->[Size<u32>;3]{
        [
            self.get_size(),
            self.get_min_size(),
            self.get_max_size()
        ]
    }

    pub const fn set_size(&mut self,size:Size<u32>)->&mut Self{
        self.size=size;
        self
    }

    pub const fn set_min_size(&mut self,min_size:Size<u32>)->&mut Self{
        self.min_size=min_size;
        self
    }

    pub const fn set_max_size(&mut self,max_size:Size<u32>)->&mut Self{
        self.max_size=max_size;
        self
    }

    pub const fn set_all_sizes(&mut self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>)->&mut Self{
        self
            .set_size(size)
            .set_min_size(min_size)
            .set_max_size(max_size)
    }
}