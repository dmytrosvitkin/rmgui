#![allow(unused)]

use rmgui::*;

#[test]
fn test(){
    let window_1:Window=Window::new_default();

    window_1.on_close(Box::new(||{}));
}

