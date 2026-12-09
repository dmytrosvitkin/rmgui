#[derive(Clone)]
pub struct Bytes{
    bytes:Box<[u8]>
}

impl Bytes{
    pub const fn new(bytes:Box<[u8]>)->Self{
        Self{
            bytes
        }
    }

    pub fn from_slice(bytes_slice:&[u8])->Self{
        Self{
            bytes:bytes_slice.into()
        }
    }

    pub fn get_bytes(&self)->Box<[u8]>{
        self.bytes.clone()
    }

    pub const fn as_bytes(&self)->&Box<[u8]>{
        &self.bytes
    }

    pub const fn as_bytes_mut(&mut self)->&mut Box<[u8]>{
        &mut self.bytes
    }

    pub const fn as_slice(&self)->&[u8]{
        &self.bytes
    }

    pub const fn as_slice_mut(&mut self)->&mut[u8]{
        &mut self.bytes
    }

    pub fn set_bytes(&mut self,bytes:Box<[u8]>)->&mut Self{
        self.bytes=bytes;
        self
    }

    pub fn set_bytes_slice(&mut self,bytes_slice:&[u8])->&mut Self{
        self.bytes=bytes_slice.into();
        self
    }
}