#[derive(mlua::UserData)]
pub struct GraphicsContext {

}

#[mlua::userdata_impl]
impl GraphicsContext {
    #[lua(skip)]
    pub fn new() -> Self {
        Self {
            
        }
    }
}