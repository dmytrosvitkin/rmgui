use crate::{Size, Window, utils::min_max_u32::*};

#[derive(Clone,Copy)]
pub struct WindowSize{
    size:Size<u32>,
    min_size:Size<u32>,
    max_size:Size<u32>,
    is_resizable:Size<bool>
}

impl WindowSize{
    pub const fn new(size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>,is_resizable:Size<bool>)->Self{
        if min_size.is_smaller_equal_than(max_size).are_all_true(){
            return Self{
                size:size
                    .min_bound(min_size)
                    .max_bound(max_size),
                min_size,
                max_size,
                is_resizable
            }
        }
        else{
            let min_size:Size<u32>=Size::new(
                0,
                0
            );
            let max_size:Size<u32>=Size::new(
                u32::MAX,
                u32::MAX
            );
            return Self{
                size:size
                    .min_bound(min_size)
                    .max_bound(max_size),
                min_size,
                max_size,
                is_resizable
            }
        }
    }

    pub const fn new_default()->Self{
        Self{
            size:Size::new(800,600),
            min_size:Size::new_min(),
            max_size:Size::new_max(),
            is_resizable:Size::new(true,true)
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

    pub const fn is_resizable(&self)->Size<bool>{
        self.is_resizable
    }

    pub const fn set_size(&mut self,size:Size<u32>)->&mut Self{
        let size:Size<u32>=size
            .min_bound(self.get_min_size())
            .max_bound(self.get_max_size());
        self.size=size;
        self
    }

    pub const fn set_min_size(&mut self,min_size:Size<u32>)->&mut Self{
        self.min_size=min_size;
        self.max_size.min_bound_mut(min_size);
        self.size.min_bound_mut(min_size);
        self
    }

    pub const fn set_max_size(&mut self,max_size:Size<u32>)->&mut Self{
        self.max_size=max_size;
        self.min_size.max_bound_mut(max_size);
        self.size.max_bound_mut(max_size);
        self
    }

    pub const fn change_is_resizable(&mut self,is_resizable:Size<bool>)->&mut Self{
        self.is_resizable=is_resizable;
        self
    }

    pub const fn set_all_sizes(&mut self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>)->&mut Self{
        if min_size.is_smaller_equal_than(max_size).are_all_true(){
            self.min_size=min_size;
            self.max_size=max_size;
            //
            self.size=size
                .min_bound(min_size)
                .max_bound(max_size);
        }
        else{
            self.size=size
                .min_bound(self.get_min_size())
                .max_bound(self.get_max_size())
        }
        self
    }

    pub const fn set_all(&mut self,size:Size<u32>,min_size:Size<u32>,max_size:Size<u32>,is_resizable:Size<bool>)->&mut Self{
        self
            .set_all_sizes(
                size,
                min_size,
                max_size
            )
            .change_is_resizable(is_resizable)
    }
}

impl Window{
    pub fn get_window_size(){}

    pub fn set_window_size(){}

    pub fn get_size(){}

    pub fn set_size(){}

    pub fn get_min_size(){}

    pub fn set_min_size(){}

    pub fn get_max_size(){}

    pub fn set_max_size(){}

    pub fn is_resizable(){}

    pub fn change_is_resizable(){}
}