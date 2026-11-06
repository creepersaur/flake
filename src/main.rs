use flake::prelude::*;

#[flake]
async fn main() {
    let mut frame = 0;
    let mut max_id = 0;

    loop {
        clear_background(WHITE);

        // create 100 textures, then free them all
        let mut batch = Vec::new();
        for _ in 0..100 {
            let img = Image::from_color(64, 64, RED, FilterType::Linear); // swap for however you build an Image
            let tex = load_texture_from_image(&img); // swap for your real loader
            max_id = max_id.max(tex.id());
            batch.push(tex);
        }
        for tex in batch {
            free_texture(tex);
        }

        frame += 1;
        if frame % 20 == 0 {
            println!("frame {frame}, total created {}, max id {max_id}", frame * 100);
        }
        // if reuse works, max_id stays around 100 forever
        assert!(max_id < 200, "ids are growing, free list isn't reusing slots");

        end_frame!();
    }
}