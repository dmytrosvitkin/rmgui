#[derive(Clone)]
pub(crate)struct Bytes{
    bytes:Box<[u8]>
}

impl Bytes{
    pub(crate)const fn new(bytes:Box<[u8]>)->Self{
        Self{
            bytes
        }
    }

    pub(crate)fn from_slice(bytes_slice:&[u8])->Self{
        Self{
            bytes:bytes_slice.into()
        }
    }

    pub(crate)const fn as_slice(&self)->&[u8]{
        &*self.bytes
    }

    pub(crate)fn get_bytes(&self)->Box<[u8]>{
        self.bytes.clone()
    }

    pub(crate)fn set_bytes(&mut self,bytes:Box<[u8]>)->&mut Self{
        self.bytes=bytes;
        self
    }

    pub(crate)fn set_bytes_slice(&mut self,bytes_slice:&[u8])->&mut Self{
        self.bytes=bytes_slice.into();
        self
    }
}