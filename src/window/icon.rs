use crate::utils::bytes::Bytes;
use crate::utils::path::Path;

#[derive(Clone)]
pub(super)struct Icons{
    window_icon:Icon,
    taskbar_icon:Icon
}

#[derive(Clone)]
pub(super)struct Icon{
    icon_path:Path,
    icon_bytes:Bytes
}