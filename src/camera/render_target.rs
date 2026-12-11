use crate::{camera::camera2d::Camera2D, model::texture::{GpuTexture, Texture}, prelude::render_target};
use wgpu::TextureView;

#[derive(Clone, Debug)]
pub struct RenderTarget {
    pub texture: Texture,
    pub depth: GpuTexture,
    pub msaa_view: TextureView,
}

impl RenderTarget {
	pub fn new(width: u32, height: u32, filter_type: crate::prelude::FilterType) -> Self {
		render_target(width, height, filter_type)
	}

	pub fn create_camera2d(&self) -> Camera2D {
		Camera2D {
			render_target: Some(self.clone()),
			..Default::default()
		}
	}
}
