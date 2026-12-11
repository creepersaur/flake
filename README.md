# Flake

<div align="center">

<img src="FlakeLogo.png" alt="drawing" width="300"/>

</div>

## An Immediate-Mode game framework

Flake is an **immediate-mode** game framework and graphics library built on WGPU + Winit. (Inspired by
macroquad). Designed to make creating apps and games easier. Supports all three main operating systems with known support for Windows.

## Getting Started

Add `flake-engine` to your `Cargo.toml` using the following command:

```asm
cargo add flake-engine
```

In your `main.rs` add the following code to create a window

```rust
use flake::prelude::*;

#[flake]
async fn main() {
    loop {
        end_frame!()
    }
}
```

The `#[flake]` proc-macro is a shorthand to get you started. Use `#[flake("my window")]` if you want a window with a
title.

---

## Drawing with Flake

Flake has a global state which means you don't have to get the context for drawing. Just write your drawing functions
directly:

```rust
loop {
    // If you don't clear the background it will be transparent
    clear_background(BLACK);

    draw_rectangle(50.0, 50.0, 200.0, 50.0, BLUE);
    draw_rectangle_lines(50.0, 50.0, 200.0, 50.0, 5.0, RED); // outline

    end_frame ! () // Remember to end the frame to avoid crashing
}
```

Flake includes many drawing functions, the most important being:

```rust
clear_background(color);

draw_text(text, x, y, font_size, font, color);
draw_rich_text(position, size, color, spans);

draw_rectangle(x, y, w, h, color);
draw_rectangle_lines(x, y, w, h, thickness, color);

draw_circle(x, y, radius, color);
draw_circle_lines(x, y, radius, thickness, color);

draw_texture(texture, x, y, w, h, color);

draw_arrow(x1, y1, x2, y2, thickness, head_size, color);
draw_line(x1, y1, x2, y2, thickness, color);
draw_poly_line(points, thickness, color, closed);
draw_poly_line_rounded(points, thickness, color, closed);

draw_triangle(x1, y1, x2, y2, x3, y3, color);
draw_triangle_lines(x1, y1, x2, y2, x3, y3, thickness, color);
draw_polygon(points, color);
draw_polygon_concave(points, color);
```

---

## Window Methods

Flake has many window methods:

```rust
get_window();
focus_window();

set_window_x(i32);
set_window_y(i32);
window_position() -> (f32, f32);
window_position_vec2() -> Vector2;
set_window_position(i32, i32);

window_width() -> f32;
window_height() -> f32;
window_size() -> Vector2;
set_window_width(u32);
set_window_height(u32);
set_window_size(u32, u32);

set_window_resizable(bool);
set_window_title( & str);
set_window_passthrough(passthrough); // whether you can click on the window
set_window_level(level); // WindowLevel::AlwaysOnTop
set_window_enabled_buttons(buttons); // WindowButtons::MAXIMIZE
set_skip_taskbar(bool);
set_window_transparent(bool); // may not work
set_window_decorations(bool);
set_window_visible(bool);
set_window_icon(path);
set_window_icon_bytes( & [u8]);

// Frames Per Second
get_fps() -> f32;
get_frames() -> usize;
get_frame_time() -> f32; // deltaTime
set_fps_capped(bool); // lets you uncap your FPS
set_target_fps(usize);
```

---

## Input in Flake

Flake supports mouse and keyboard inputs as of now. Controller support may be added in the future.

### Mouse Methods:

```rust
mouse_position() -> (f32, f32);
mouse_position_vec2() -> Vector2;
mouse_screen_position() -> (f32, f32);
mouse_screen_position_vec2() -> Vector2;

mouse_wheel() -> Vector2;

is_mouse_button_down(MouseButton) -> bool; // held
is_mouse_button_pressed(MouseButton) -> bool; // clicked this frame
is_mouse_button_released(MouseButton) -> bool; // released this frame

// -- GLOBAL ------------------------------------------------------------
// (Global methods, even when the window isn't focused)

mouse_position_global() -> (f32, f32);
mouse_position_vec2_global() -> Vector2;
mouse_screen_position_global() -> (f32, f32);
mouse_screen_position_vec2_global() -> Vector2;

mouse_wheel_global() -> Vector2;

is_mouse_button_down_global(MouseButton) -> bool; // held
is_mouse_button_pressed_global(MouseButton) -> bool; // clicked this frame
is_mouse_button_released_global(MouseButton) -> bool; // released this frame
```

### Keyboard Methods

```rust
is_key_down(KeyCode) -> bool; // held
is_key_pressed(KeyCode) -> bool; // held
is_key_released(KeyCode) -> bool; // held

// Returns -1 if left is held and 1 if right is held and 0 if both/none;
get_axis(left: KeyCode, right: KeyCode) -> f32;

// Returns a Vector2, similar to get_axis() but for 2 axes
get_vector(left, right, up, down) -> Vector2;

// -- GLOBAL ------------------------------------------------------------
// (Global methods, even when the window isn't focused)

is_key_down_global(KeyCode) -> bool; // held
is_key_pressed_global(KeyCode) -> bool; // held
is_key_released_global(KeyCode) -> bool; // held

get_axis_global(left: KeyCode, right: KeyCode) -> f32;

get_vector_global(left, right, up, down) -> Vector2;

// Returns the name of the last char pressed (None if couldn't get it)
last_key_name() -> Option<String>;

// The text typed this frame;
typed_text() -> String;

// Swallows a key before reaching the OS. App can still detect them.
block_key(KeyCode);
unblock_key(KeyCode);
```

---

## Text in Flake

By default, Flake is bundled with **JetBrains Mono** 💖. Text also supports using newlines like `\n`.

```rs
draw_text(text: &str, x: f32, y: f32, font_size: f32, font: Option<Font>, color: Color);
```

### Loading Fonts

Load a font using the following:

```rust
let my_font = load_font_from_path("Arial.ttf");
// or
let my_font = load_font_from_bytes( & [u8]);
// or
let my_font = Font::from_id(1); // if the font is already loaded into wgpu.
```

Please do **NOT** load fonts inside the `loop {}` to avoid lag. Fonts are expensive. They should be loaded before the
loop.

You can use a font like this:

```rust
draw_text("This is using a Font", 20.0, 20.0, 16.0, Some( & my_font) RED);
```

**Note:** Fonts can be `clone()`'d without any overhead.

### RichText

RichText is a section of multiple `Span`s of text which have their own properties (Text, Color, Font, Size). Useful for
writing text with formatting or for dialog in games. It takes in an iterable of `Span`s to avoid allocation.

```rust
draw_richtext(vec2(10.0, 10.0), 16.0, WHITE, & [
    span("Hello,\n    my name is "),
    span("John Doe")
        .with_font(Some( & my_font))
        .with_size(30.0)
        .with_color(RED)
]);
```

## Measuring Text

If you need to get the width and height of some text before drawing (Such as for centering/aligning text) you can use
the
`measure_text()` function.

```rust
measure_text(text: & str, font_size: f32, font: Option<Font>) -> Vector2;
```

Where `.x` and `.y` give the width and height respectively.

---

## Textures and Images

Flake supports loading, and writing to Images and drawing textures. Textures support `FilterType::Nearest` for pixelated
and `FilterType::Linear` for smooth images. (default = Linear)

### Example

```rust
// Before the `loop {}`
let my_texture = load_texture("src/Cupcake.png");
```

```rust
// Inside `loop {}`
draw_texture(my_texture, 50.0, 50.0, 100.0, 100.0, WHITE);
```

```rust
// To delete a texture and avoid memory leaks
free_texture(my_texture);
```

### Loading a Texture

You can load a texture by using these methods:

```rust
load_texture(path);
load_texture_with_filter_type(path, FilterType);
// or
load_texture_from_bytes(&[u8]);
load_texture_from_bytes_with_filter_type(&[u8], FilterType);
// or
load_texture_from_data(width, height, &[f32]) // R, G, B, A pixel data from 0-1
load_texture_from_data_with_filter_type(width, height, &[f32], FilterType);
// or
load_texture_from_image(&Image);
```

### Updating a Texture

You can update the data in a `Texture` using an `Image` by using the following:

```rust
update_texture(my_texture, &Image);
// or
my_texture.update(&Image);
```

### Drawing a Texture

```rust
draw_texture(my_texture, x, y, w, h, color); // tint the texture using a Color
draw_texture_ex(my_texture, x, y, params);   // DrawTextureParams
```

Extra texture drawing parameters, called `DrawTextureParams` allow you to draw
a part of the texture rather than the entire texture and even rotate or flip it.

```rust
pub struct DrawTextureParams {
    pub dest_size: Option<Vector2>,
    pub source: Option<Rect>, // x, y, w, h in pixels
    pub rotation: f32,        // radians
    pub pivot: Option<Vector2>, // world coords, default = center
    pub flip_x: bool,
    pub flip_y: bool,
    pub color: Color,
}
```

### Freeing a Texture

Textures can be relatively expensive, and storing a lot of high resolution ones at the same time
(such as for video playback or animations) can take up too much memory.

If you keep making new textures you'll get a `wgpu: out of memory` error, or a memory leak.
To avoid this, you can free/delete a texture. This will free up VRAM and let you create more textures:

```rust
free_texture(my_texture);
```

---

## RenderTarget

A render target is a separate surface on which you can draw.
Useful if you want to make a scrolling surface or for clipping some objects.

Instead of drawing to the screen, you can create a camera that uses the render target
instead, then switch it back to the default screen camera afterward.

```rust
// Create a render target using a width and height
let target = render_target(100, 100, FilterType::Linear);

// Create a camera that uses the target.
let cam = Camera2D {
    render_target: Some(target.clone()),
    ..Default::default()
};
```
**Or just use the shorthand:**
```rust
let (target, cam) = render_target_with_cam2d(100, 100, FilterType::Linear);
```

It is advised that you create the target and the camera before the `loop {}`
since creating targets infinitely at runtime will clog memory and speed.

To draw to this target you must set the currently active camera to one that
uses the render target.
The camera we made can be used using:

```rust
set_camera(&cam);

// Now we can draw to the target instead of the main window
clear_background(YELLOW); // fill the target's texture with YELLOW
draw_circle(0.0, 0.0, 50.0, RED);
draw_rectangle(75.0, 75.0, 200.0, 200.0, BLUE);
```

> <u>**Note:**</u> You cannot draw the RenderTarget texture while
> already using its camera as that will give you a WGPU error.

When you draw on a render target everything outside will get cut off.
Scrolling UI or rectangular clipping masks utilize this feature.

Remember to switch back to the default camera so that you actually draw to the window:

```rust
set_default_camera();

// Draw the RenderTarget's texture at (0, 0) with size (100, 100)
draw_texture(target.texture, 0.0, 0.0, 100.0, 100.0, WHITE);
```

### Cleaning Up

When you're done with a RenderTarget you can call `free()` or `destroy()` on it (same thing).
This frees up VRAM. But remember to check if a target is still valid using the `freed()` method.

---

# Flake Types

Flake gives you access to a lot of new enums and structs. All exported through the prelude.
(Some are exported versions of those from its dependencies).

A few of these include:

### - `Rect`

Short for rectangle, is a struct that contains methods for Rectangle related operations.
Some of which include point intersections, AABB and OBB collisions, etc. It does not carry rotation data.

```rust
struct Rect {
    x: f32,
    y: f32,
    w: f32, // width
    h: f32, // height
}
```

You can create a rect using `Rect::new()` or `rect()` and its many other creation methods.

<details>
<summary>More Information on Rect</summary>

`Rect { x, y, w, h }` is `Debug + Clone + Copy + Default + PartialEq + PartialOrd` and converts `Into<[f32; 4]>`.

### Constructors

| Method | Description |
| --- | --- |
| `Rect::new(x, y, w, h)` | Create from position and size |
| `Rect::from_corners(a, b)` | From two corner points (any order) |
| `Rect::from_center(center, w, h)` | Centered on a point |

### Edges

`left()`, `right()`, `top()`, `bottom()`

### Points

| Method | Description |
| --- | --- |
| `top_left()`, `top_right()`, `bottom_left()`, `bottom_right()` | Corner points |
| `corners()` | All four corners |
| `center()` | Center point |
| `xy()` / `position()` | Position as `Vector2` |
| `wh()` / `size()` | Size as `Vector2` |
| `xw()`, `xh()`, `yw()`, `yh()` | Mixed component pairs |
| `to_array()` | `[x, y, w, h]` |

### Measurements

`area()`, `perimeter()`

### Builders (return a new Rect)

| Method | Description |
| --- | --- |
| `with_x(x)`, `with_y(y)`, `with_w(w)`, `with_h(h)` | Replace one field |
| `with_position(pos)`, `with_position_xy(x, y)` | Replace position |
| `with_size(size)` | Replace size |
| `translated(offset)` | Move by an offset |
| `centered_at(center)` | Move so the center is at a point |
| `inflated(amount)` | Grow/shrink on all sides (negative shrinks) |
| `scaled(factor)` | Scale around the top-left corner |
| `scaled_from_center(factor)` | Scale around the center |
| `union(other)` | Smallest rect containing both |
| `normalized()` | Fix negative width/height |
| `lerp(other, t)` | Interpolate between two rects |
| `clamp_point(point)` | Clamp a point inside the rect |

### Mutating

| Method | Description |
| --- | --- |
| `change_position_by(offset)` | Move in place |
| `change_size_by(offset)` | Resize in place |
| `update(new_rect)` | Overwrite and return the new rect |

### Point and mouse tests

| Method | Description |
| --- | --- |
| `contains_point(x, y)` / `contains_point_vec2(p)` | Inside or on the edge |
| `contains_point_fully(x, y)` / `contains_point_fully_vec2(p)` | Strictly inside |
| `contains_mouse()` / `contains_mouse_fully()` | Mouse test (window-relative) |
| `contains_mouse_global()` / `contains_mouse_fully_global()` | Mouse test, works while unfocused |

### AABB collision

| Method | Description |
| --- | --- |
| `intersects(other)` | Overlap test |
| `intersection(other)` | Overlapping region as `Option<Rect>` |
| `contains_rect_fully(other)` | `self` fully contains `other` |
| `resolve_collision(other)` | Push `self` out of `other`, returns normal |

### OBB collision (rotated, SAT)

| Method | Description |
| --- | --- |
| `intersection_obb(angle, other, other_angle)` | Minimum translation vector, or `None` |
| `intersects_obb(angle, other, other_angle)` | Bool-only test |
| `resolve_collision_obb(angle, other, other_angle)` | Push `self` out, returns normal |
| `corners_by_angle(angle)` | Corners rotated around the center |

### Drawing

| Method | Description |
| --- | --- |
| `draw(color)` | Filled |
| `draw_rounded(radius, color)` | Filled, rounded |
| `draw_rounded_ex(tl, tr, bl, br, color)` | Filled, per-corner radii |
| `draw_lines(thickness, color)` | Outline |
| `draw_lines_rounded(radius, thickness, color)` | Rounded outline |
| `draw_lines_rounded_ex(tl, tr, bl, br, thickness, color)` | Outline, per-corner radii |
| `draw_rotated(angle, color)` | Filled, rotated around the center |
| `draw_lines_rotated(angle, thickness, color)` | Outline, rotated |

</details>

### - `Color`

A color stored as four `f32` channels (RGBA), each from 0.0 to 1.0. Defaults to `BLACK`.

```rust
struct Color {
    r: f32,
    g: f32,
    b: f32,
    a: f32, // alpha / transparency
}
```

You can create a color using `Color::new()` or one of the many constants like `RED` and `WHITE`.

<details>
<summary>More Information on Color</summary>

`Color` is `Debug + Clone + Copy + PartialEq` and can be sent to the GPU as-is (`bytemuck::Pod`).

### Constructors

| Method | Description |
| --- | --- |
| `Color::new(r, g, b, a)` | From normalized channels (0-1) |
| `Color::from_rgb(r, g, b)` | Normalized, alpha = 1 |
| `Color::from_rgba8(r, g, b, a)` | From 0-255 values |
| `Color::from_rgb8(r, g, b)` | From 0-255 values, alpha = 1 |
| `Color::from_hsv(h, s, v)` / `from_hsva(h, s, v, a)` | From hue, saturation, value (all 0-1) |
| `Color::from_hex("#RRGGBB")` | Accepts `RGB`, `RGBA`, `RRGGBB`, `RRGGBBAA`, with or without `#`. Returns `Option<Color>` |
| `Color::splat(v)` / `splat_alpha(v, a)` | Same value for R, G and B |
| `Color::from_vec3(v)` / `from_vec4(v)` | From a `Vector3` / `Vector4` |

### Modifying (return a new Color)

| Method | Description |
| --- | --- |
| `with_alpha(a)` | Same color, different alpha |
| `lerp(other, t)` | Interpolate to another color |
| `clamped()` | Clamp all channels to 0-1 |

### Converting

| Method | Description |
| --- | --- |
| `to_array()` / `to_array_rgb()` | `[r, g, b, a]` / `[r, g, b]` as `f32` |
| `to_rgb()` / `to_rgba()` | Tuples of `u8` (0-255) |
| `to_hsv()` / `to_hsva()` | Tuples of 0-1 values |
| `to_hex()` / `to_hex_alpha()` | `"#RRGGBB"` / `"#RRGGBBAA"` |
| `to_vec3()` / `to_vec4()` | As `Vector3` / `Vector4` |
| `to_wgpu()` | As `wgpu::Color` |

`From` / `Into` also work with `[f32; 3]`, `[f32; 4]`, `(f32, f32, f32)` and `(f32, f32, f32, f32)`.

### Math

`+`, `-`, `*`, `/` between two colors (per channel), `*` and `/` with an `f32`, and the matching `+=`, `-=`, `*=`, `/=`.

### Constants

Every constant works as `RED` or `Color::RED`.

| Constants |
| --- |
| `TRANSPARENT`, `WHITE`, `BLACK`, `LIGHT_BLACK` |
| `GRAY`, `DARK_GRAY`, `LIGHT_GRAY` |
| `RED`, `GREEN`, `BLUE`, `YELLOW`, `MAGENTA`, `PURPLE`, `CYAN`, `ORANGE` |
| `DARK_` and `LIGHT_` versions of each color above (e.g. `DARK_RED`, `LIGHT_BLUE`) |

</details>

---

### - `Span`

A single piece of text used by `draw_rich_text()`. Any property left unset falls back to the defaults passed to `draw_rich_text()`.

```rust
struct Span<'a> {
    text: &'a str,
    color: Option<Color>,
    size: Option<f32>,
    font_id: Option<FontId>,
}
```

You can create a span using `Span::new()` or `span()` and chain the `with_` methods.

<details>
<summary>More Information on Span</summary>

`Span` is `Debug + Clone + Copy`. All methods are `const`.

| Method | Description |
| --- | --- |
| `Span::new(text)` | Create a span from text |
| `with_color(color)` | Set the color |
| `with_size(size)` | Set the font size |
| `with_font(Some(&font))` | Set the font (`None` for the default) |

```rust
draw_rich_text(vec2(10.0, 10.0), 16.0, None, WHITE, &[
    Span::new("Hello, "),
    Span::new("world").with_color(RED).with_size(30.0),
]);
```

</details>

---

### - `Timer`

A timer that counts down each frame. It can be paused, extended, repeated and awaited. Timers do nothing until they are added to the timer list with `add_timer()` or `start()`.

```rust
struct Timer(Rc<RefCell<TimerData>>);

struct TimerData {
    time_left: f32,
    paused: bool,
    is_active: bool, // in the timer list
    repeating: bool,
}
```

You can create a timer using `Timer::new()` or `Timer::new_repeating()`. Create it before the `loop {}`.

<details>
<summary>More Information on Timer</summary>

`Timer` is `Clone + PartialEq`. Cloning is cheap and shares the same state. Read fields with `timer.0.borrow()`. A finished timer is removed from the timer list.

### Creating and starting

| Method | Description |
| --- | --- |
| `Timer::new(seconds)` | One-shot timer |
| `Timer::new_repeating(seconds)` | Restarts after completing |
| `start()` / `add_timer(timer)` | Add to the timer list |
| `restart()` | Reset and start again |

### Checking

| Method | Description |
| --- | --- |
| `completed()` | Just completed this frame |
| `ongoing()` | Time left > 0 |
| `is_active()` | In the timer list |
| `on_completion(\|\| {...})` | Run an action on completion (call every frame) |
| `completed_and_restart()` | `completed()`, and restarts if true |
| `wait().await` | Async wait until completed |

### Controlling

| Method | Description |
| --- | --- |
| `pause()`, `unpause()` | Pause control |
| `set_paused(bool)`, `toggle_paused()` | Pause control |
| `extend(seconds)` | Add (or subtract) time |
| `reset()` | Back to the original time (ignores `extend()`) |
| `finish()` | Set time left to 0 |
| `tick(dt)` | Tick down manually (done automatically) |

</details>

---

### - `Font`

A handle to a loaded font. Cloning is free since the data is shared.

```rust
struct Font {
    id: FontId,
    data: Arc<[u8]>,
}
```

You can create a font using `load_font_from_path()` or `load_font_from_bytes()`, which also register it for you. Load fonts before the `loop {}`.

<details>
<summary>More Information on Font</summary>

`Font` is `Clone + PartialEq`.

| Method | Description |
| --- | --- |
| `Font::from_path(id, path)` | Read a font file (panics if missing) |
| `Font::from_bytes(id, &[u8])` | From a byte slice |
| `Font::from_bytes_vec(id, Vec<u8>)` | From an owned `Vec` |
| `Font::from_id(id)` | Refer to an already-loaded font |
| `Font::from_font_id(FontId)` | Same, from a `FontId` |

</details>

---

### - `Image`

CPU-side pixel data in RGBA format (`4 * w * h` bytes, 8 bits per channel). Use it to edit pixels, then upload it to a `Texture`.

```rust
struct Image {
    width: u32,
    height: u32,
    data: Vec<u8>,
    filter_type: FilterType,
}
```

You can create an image using `Image::new()`, `Image::from_color()` and its other creation methods.

<details>
<summary>More Information on Image</summary>

`Image` is `Debug + Clone + Default`. Colors passed to or returned from its methods are normalized (0.0 to 1.0).

### Creating

| Method | Description |
| --- | --- |
| `Image::new(w, h, filter)` | Transparent image |
| `Image::from_color(w, h, color, filter)` | Filled with one color |
| `Image::from_data(w, h, filter, Vec<u8>)` | Wrap an RGBA buffer |
| `Image::from_pixels(w, h, filter, Vec<Color>)` | From a list of colors |
| `Image::from_dynamic(&DynamicImage, filter)` | From the `image` crate |
| `with_filter_type(filter)` | Change the filter type |

### Pixels

| Method | Description |
| --- | --- |
| `set_pixel(x, y, color)` | Set a pixel (ignored if out of bounds) |
| `get_pixel(x, y)` | `Option<Color>` |
| `clear([r, g, b, a])` | Fill the whole image |

### Converting

| Method | Description |
| --- | --- |
| `to_dynamic()` | `image::DynamicImage` |
| `to_rgba8_buffer()` | `image::RgbaImage` |

Upload it with `load_texture_from_image(&image)` or `update_texture(texture, &image)`. When updating, the image must be the same size as the texture.

</details>

---

### - `Vector2`, `Vector3`, `Vector4`

Short for 2D, 3D and 4D vectors of `f32`. They are aliases of the `cgmath` types, so every `cgmath` method works. `Quaternion` is exported too.

```rust
struct Vector2 { x: f32, y: f32 }
struct Vector3 { x: f32, y: f32, z: f32 }
struct Vector4 { x: f32, y: f32, z: f32, w: f32 }
```

You can create a vector using `vec2()`, `vec3()`, `vec4()` or `Vector2::new()`.

<details>
<summary>More Information on Vectors</summary>

Common `cgmath` methods include `dot`, `cross` (`Vector3`), `magnitude`, `normalize` and `zero()`. Flake adds the following:

| Method | Works on | Description |
| --- | --- | --- |
| `normalize_or_zero()` | All vectors | Normalize, or zero if the length is 0 |
| `one()` | All vectors | All components 1 |
| `neg_one()` | All vectors | All components -1 |
| `angle_rad()` | `Vector2` | Angle in radians [-π, π] relative to (1, 0) |
| `angle_towards(target)` | `Vector2` | Angle looking from this point toward a target |
| `lerp(a, b, t)` | Free function | Linear interpolation |

</details>
