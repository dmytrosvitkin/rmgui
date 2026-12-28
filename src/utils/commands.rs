pub type Command=Option<Box<dyn FnMut()+Send+Sync+'static>>;

pub(crate)fn some_box_command<C:FnMut()+Send+Sync+'static>(command:C)->Command{
    Some(Box::new(command))
}