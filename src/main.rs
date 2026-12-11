use flake::prelude::*;

#[flake]
async fn main() {
	let image = Image::from_data(2, 2, FilterType::Nearest, &[
		255, 0, 0, 255,
		0, 255, 0, 255,
		0, 0, 255, 255,
		255, 255, 0, 255
	]);

	// Create an empty texture and update it with the Image
	let texture = create_empty_texture(2, 2, FilterType::Nearest);
	texture.update(&image);

	// Get the image back from the texture and save it to `hello.png`
	let texture_image = get_image_from_texture(&texture).unwrap();
	texture_image.save_as("hello.png").expect("Failed to save image");

    loop {
		clear_background(BLACK);

        end_frame!();
    }
}
