use flake::prelude::*;

#[flake]
async fn main() {
	let texture = load_texture_from_data(2, 1, &[
		1.0, 0.0, 0.0, 1.0,
		0.0, 0.0, 0.0, 0.0
	]);

    loop {
		set_default_camera();
        clear_background(BLACK);
		draw_texture_ex(texture, 0.0, 0.0, DrawTextureParams {
			dest_size: Some(vec2(100.0, 100.0)),
			corner_radius: vec4(40.0, 40.0, 40.0, 40.0),
			..Default::default()
		});

        end_frame!();
    }
}
