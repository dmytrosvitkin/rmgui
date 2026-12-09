use super::min_max_u32::*;

#[cfg(feature="half_max_size")]
const HALF_U32:u32=u32::MAX/2;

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

    pub const fn as_width(&self)->&T{
        &self.width
    }

    pub const fn as_width_mut(&mut self)->&mut T{
        &mut self.width
    }

    pub const fn as_height(&self)->&T{
        &self.height
    }

    pub const fn as_height_mut(&mut self)->&mut T{
        &mut self.height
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

impl Size<u32>{
    pub const fn new_min()->Self{
        Self::new(
            u32::MIN,
            u32::MIN
        )
    }

    pub const fn new_max()->Self{
        Self::new(
            u32::MAX,
            u32::MAX
        )
    }

    pub const fn is_min(&self)->Size<bool>{
        Size::new(
            self.get_width()==0,
            self.get_height()==0
        )
    }

    #[cfg(feature="half_max_size")]
    pub const fn is_max(&self)->Size<bool>{
        Size::new(
            self.get_width()>HALF_U32,
            self.get_height()>HALF_U32
        )
    }

    #[cfg(not(feature="half_max_size"))]
    pub const fn is_max(&self)->Size<bool>{
        Size::new(
            self.get_width()==u32::MAX,
            self.get_height()==u32::MAX
        )
    }

    pub const fn min_bound(&self,min_bound:Size<u32>)->Self{
        Self::new(
            max_u32(self.get_width(),min_bound.get_width()),
            max_u32(self.get_height(),min_bound.get_height())
        )
    }

    pub const fn max_bound(&self,max_bound:Size<u32>)->Self{
        Self::new(
            min_u32(self.get_width(),max_bound.get_width()),
            min_u32(self.get_height(),max_bound.get_height())
        )
    }

    pub const fn min_bound_mut(&mut self,min_bound:Size<u32>)->&mut Self{
        self.set_width_height(
            max_u32(self.get_width(),min_bound.get_width()),
            max_u32(self.get_height(),min_bound.get_height())
        )
    }

    pub const fn max_bound_mut(&mut self,max_bound:Size<u32>)->&mut Self{
        self.set_width_height(
            min_u32(self.get_width(),max_bound.get_width()),
            min_u32(self.get_height(),max_bound.get_height())
        )
    }

    pub const fn is_smaller_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_width()<another_size.get_width(),
            self.get_height()<another_size.get_height()
        )
    }
    
    pub const fn is_larger_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_width()>another_size.get_width(),
            self.get_height()>another_size.get_height()
        )
    }

    pub const fn is_smaller_equal_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_width()<=another_size.get_width(),
            self.get_height()<=another_size.get_height()
        )
    }

    pub const fn is_larger_equal_than(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_width()>=another_size.get_width(),
            self.get_height()>=another_size.get_height()
        )
    }

    pub const fn is_equal_to(&self,another_size:Size<u32>)->Size<bool>{
        Size::new(
            self.get_width()==another_size.get_width(),
            self.get_height()==another_size.get_width()
        )
    }
}

impl Size<bool>{
    pub const fn are_all_true(&self)->bool{
        self.get_width()&&
        self.get_height()
    }

    pub const fn is_any_true(&self)->bool{
        self.get_width()||
        self.get_height()
    }

    pub const fn are_all_false(&self)->bool{
        !self.is_any_true()
    }

    pub const fn is_any_false(&self)->bool{
        !self.are_all_true()
    }
}