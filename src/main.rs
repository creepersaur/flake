use flake::prelude::*;

#[flake]
async fn main() {
    let (target, cam) = render_target_with_cam2d(100, 200, FilterType::Linear);

    loop {
		if !target.freed() {
			set_camera(&cam);
			draw_circle(0.0, 0.0, 50.0, BLUE);
			clear_background(RED);
		}

		set_default_camera();
        clear_background(BLACK);
		draw_texture_ex(target.texture, 0.0, 0.0, DrawTextureParams {
			corner_radius: vec4(40.0, 40.0, 40.0, 40.0),
			..Default::default()
		});

        end_frame!();
    }
}
