#![allow(
    dead_code,
    unsafe_op_in_unsafe_fn,
    unused_variables,
    clippy::too_many_arguments,
    clippy::unnecessary_wraps
)]

mod app;
mod appdata;
mod buffer;
mod command_buffers;
mod debug;
mod depth_objects;
mod descriptor_pool;
mod descriptor_sets;
mod framebuffers;
mod image_view;
mod index_buffer;
mod instance;
mod logical_device;
mod physical_device;
mod pipeline;
mod presentation;
mod queue_family_indices;
mod render_object;
mod render_pass;
mod swapchain;
mod texture;
mod uniform_buffer;
mod utils;
mod vertex;
mod vertex_buffer;

use anyhow::{Result, anyhow};

use thiserror::Error;

use log::*;

pub use vulkanalia::Version;
pub use vulkanalia::loader::{LIBRARY, LibloadingLoader};
pub use vulkanalia::prelude::v1_0::*;
pub use vulkanalia::vk::{
    ExtDebugUtilsExtensionInstanceCommands, KhrSurfaceExtensionInstanceCommands,
    KhrSwapchainExtensionDeviceCommands,
};
pub use vulkanalia::window as vk_window;

use winit::dpi::LogicalSize;
use winit::error::EventLoopError;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::window::{Window, WindowBuilder}; // Probably this

use std::collections::HashSet;
use std::ffi::CStr;
use std::os::raw::c_void;

pub use app::*;
pub use appdata::*;
use buffer::*;
use command_buffers::*;
use debug::*;
use depth_objects::*;
use descriptor_pool::*;
pub use descriptor_sets::*;
use framebuffers::*;
pub use image_view::*;
pub use index_buffer::*;
use instance::create_instance;
use logical_device::*;
use physical_device::*;
use pipeline::*;
use presentation::*;
use queue_family_indices::*;
use render_pass::*;
use swapchain::*;
pub use texture::*;
use uniform_buffer::*;
pub use utils::*;
pub use vertex::*;
pub use vertex_buffer::*;

const DEVICE_EXTENSIONS: &[vk::ExtensionName] = &[vk::KHR_SWAPCHAIN_EXTENSION.name];

const USE_ONLY_DISCRETE_GPU: bool = false;
const USE_ONLY_GPU_WITH_GEOMETRY_SHADER_SUPPORT: bool = true;

const PORTABILITY_MACOS_VERSION: Version = Version::new(1, 3, 216);
const VALIDATION_ENABLED: bool = cfg!(debug_assertions);
const VALIDATION_LAYER: vk::ExtensionName =
    vk::ExtensionName::from_bytes(b"VK_LAYER_KHRONOS_validation");

const MAX_FRAMES_IN_FLIGHT: usize = 2;

pub fn create_window(title: &str, width: u16, height: u16) -> Result<(EventLoop<()>, Window)> {
    let event_loop = EventLoop::new()?;
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(width, height))
        .build(&event_loop)?;
    Ok((event_loop, window))
}

pub fn create_app(window: &Window) -> App {
    let app = unsafe { App::create(window) };
    app.unwrap()
}

pub fn main() -> Result<()> {
    pretty_env_logger::init();

    let event_loop = EventLoop::new()?;

    let window = WindowBuilder::new()
        .with_title("My cute game engine")
        .with_inner_size(LogicalSize::new(1024, 768))
        .build(&event_loop)?;

    let mut app = unsafe { App::create(&window)? };
    let mut minimized = false;

    let _ = event_loop.run(move |event, elwt| match event {
        Event::AboutToWait => window.request_redraw(),
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::RedrawRequested if !elwt.exiting() && !minimized => {
                unsafe { app.render(&window) }.unwrap()
            }
            WindowEvent::CloseRequested => {
                elwt.exit();
                unsafe {
                    app.destroy();
                }
            }
            WindowEvent::Resized(size) => {
                if size.width == 0 || size.height == 0 {
                    minimized = true;
                } else {
                    minimized = false;
                    app.resized = true;
                }
            }
            _ => {}
        },
        _ => {}
    });
    Ok(())
}
