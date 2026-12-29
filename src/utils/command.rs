pub(crate)type BoxedCommand=Box<dyn FnMut()+Send+Sync+'static>;

pub(crate)fn box_command<C:FnMut()+Send+Sync+'static>(command:C)->BoxedCommand{
    Box::new(command)
}

pub(crate)fn some_box_command<C:FnMut()+Send+Sync+'static>(command:C)->Option<BoxedCommand>{
    Some(box_command(command))
}