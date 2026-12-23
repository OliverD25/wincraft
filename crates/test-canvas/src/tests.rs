use egui::epaint::{ImageDelta, Mesh};
use egui::{pos2, vec2, Rect, TextureOptions};

use super::*;

const RED: Color32 = Color32::from_rgb(200, 10, 20);

/// A canvas of 8 x 4 points with one red box over its left half.
fn painted(scale: f32) -> Canvas {
    let mut canvas = Canvas::new(scale);
    canvas.on = true;
    let white = ColorImage::filled([1, 1], Color32::WHITE);
    let mut textures = TexturesDelta::default();
    let whole = ImageDelta::full(white, TextureOptions::LINEAR);
    textures
        .set
        .entry(TextureId::default())
        .or_default()
        .push(whole);
    canvas.take(&textures);
    textures.clear();
    let mut mesh = Mesh::default();
    mesh.add_colored_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(4.0, 4.0)), RED);
    let shape = ClippedPrimitive {
        clip_rect: Rect::EVERYTHING,
        primitive: Primitive::Mesh(mesh),
    };
    canvas.draw(&[shape], vec2(8.0, 4.0));
    canvas
}

#[test]
fn a_box_fills_its_own_pixels_once() {
    for (scale, width, height) in [(1.0, 8, 4), (2.0, 16, 8)] {
        let canvas = painted(scale);
        assert_eq!((canvas.width, canvas.pixels.len()), (width, width * height));
        for (at, pixel) in canvas.pixels.iter().enumerate() {
            let red = at % width < width / 2;
            let wanted = if red { [200.0, 10.0, 20.0] } else { [0.0; 3] };
            for (is, wanted) in pixel.iter().zip(wanted) {
                assert!((is - wanted).abs() < 0.01, "pixel {at}: {pixel:?}");
            }
        }
    }
}

#[test]
fn nothing_is_painted_while_it_is_off() {
    let mut canvas = Canvas::new(1.0);
    canvas.draw(&[], vec2(8.0, 4.0));
    assert!(canvas.pixels.is_empty());
}

#[test]
fn the_files_are_pngs_of_the_right_size() {
    let folder = std::env::temp_dir().join(format!("test-canvas-{}", std::process::id()));
    let (frame, card) = (folder.join("frame.png"), folder.join("card.png"));
    painted(2.0).save(&frame);
    save_card(&card, 2, &[0, 0xFF01_0203, 0, 0], Color32::WHITE);
    for (file, size) in [(frame, [16u32, 8]), (card, [2, 2])] {
        let bytes = std::fs::read(file).expect("the picture");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(bytes[16..20], size[0].to_be_bytes());
        assert_eq!(bytes[20..24], size[1].to_be_bytes());
        // The check sum every PNG ends with.
        assert_eq!(bytes[bytes.len() - 4..], [0xAE, 0x42, 0x60, 0x82]);
    }
    std::fs::remove_dir_all(folder).expect("the folder goes");
}
