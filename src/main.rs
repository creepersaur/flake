use flake::prelude::*;

#[flake]
async fn main() {
    let (target, cam) = render_target_with_cam2d(100, 200, FilterType::Linear);

    loop {
		set_camera(&cam);
		draw_circle(0.0, 0.0, 50.0, BLUE);
		clear_background(RED);

		set_default_camera();
        clear_background(BLACK);
		draw_texture(target.texture, 0.0, 0.0, 100.0, 200.0, WHITE);

        end_frame!();
    }
}
