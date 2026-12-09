use rmgui::*;

#[test]
fn test(){
    let window_1:Window=Window::new_default();
    let a=WindowPosition::new(Position::new(20,20));
    let window_1_width=window_1.get_window_size().unwrap().get_max_size().is_max().are_all_true();
}
