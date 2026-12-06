use crate::utils::bytes::Bytes;
use crate::utils::path::Path;

#[derive(Clone)]
pub(super)struct Icon{
    icon_path:Path,
    icon_bytes:Bytes
}

#[derive(Clone)]
pub(super)struct Icons{
    window_icon:Option<Icon>,
    taskbar_icon:Option<Icon>
}