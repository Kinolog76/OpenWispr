//! macOS menu bar event loop. AppKit objects stay on the main thread.

use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
use winit::window::WindowId;

use crate::single_instance;
pub use crate::single_instance::signal_config_reload;

pub struct Signals;

impl Signals {
    pub fn new() -> Self {
        Self
    }

    pub fn take_reload(&self) -> bool {
        single_instance::take_reload()
    }

    pub fn take_show_settings(&self) -> bool {
        single_instance::take_show_settings()
    }

    pub fn set_model_ready(&self, ready: bool) {
        single_instance::set_model_ready(ready);
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        single_instance::set_model_ready(false);
    }
}

struct MenuBar<I, F> {
    init: Option<I>,
    tick: Option<F>,
}

impl<I: FnOnce() -> Option<F>, F: FnMut() -> bool> ApplicationHandler for MenuBar<I, F> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(init) = self.init.take() {
            self.tick = init();
            if self.tick.is_none() {
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(tick) = self.tick.as_mut()
            && !tick()
        {
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(50),
        ));
    }
}

pub fn run<F: FnMut() -> bool>(init: impl FnOnce() -> Option<F>) -> Result<(), EventLoopError> {
    EventLoop::builder()
        .with_activation_policy(ActivationPolicy::Accessory)
        .build()?
        .run_app(&mut MenuBar {
            init: Some(init),
            tick: None,
        })
}

pub fn report_startup_error(message: &str) {
    eprintln!("openwispr: {message}");
}
