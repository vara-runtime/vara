use std::sync::Arc;

use mlua::ExternalResult;
use winit::{application::ApplicationHandler, event::{KeyEvent, WindowEvent}, event_loop::EventLoop, keyboard::PhysicalKey, window::Window};

use crate::ui::render::renderstate::RenderState;

#[derive(mlua::UserData)]
pub struct UiContext {
    #[lua(skip)]
    render_state: Option<RenderState>
}

#[mlua::userdata_impl]
impl UiContext{
    #[lua(skip)]
    pub fn new() -> Self {
        Self {
            render_state: None
        }
    }

    fn run(&mut self) -> mlua::Result<()> {
        let event_loop = EventLoop::with_user_event().build().into_lua_err()?;
        event_loop.run_app(self).into_lua_err()?;

        Ok(())
    }
}

impl ApplicationHandler<RenderState> for UiContext {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attribuites = Window::default_attributes();

        // will remove unwraps later
        let window = Arc::new(event_loop.create_window(window_attribuites).unwrap());
        self.render_state = Some(smol::block_on(RenderState::new(window)).unwrap())
    }

    fn user_event(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop, event: RenderState) {
        self.render_state = Some(event)
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    )
    {
        let state = match &mut self.render_state {
            Some(state) => state,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                state.resize(size.width,size.height);
            },
            WindowEvent::RedrawRequested => {
                match state.render() {
                    Ok(_) => {}
                    Err(e) => {
                        println!("ui error: {}",e);
                        event_loop.exit();
                    }
                };
            },
             WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => state.handle_key(event_loop, code, key_state.is_pressed()),
            _ => {}
        }
    }
}