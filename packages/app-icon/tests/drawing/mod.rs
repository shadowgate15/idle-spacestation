//! What every platform's icon looks like. Phones cut the corners off themselves, so theirs are
//! full squares. Elsewhere the icon is shown as it is, so it comes with its corners cut.

use std::{error::Error, io::Cursor};

use image::{codecs::webp::WebPEncoder, ExtendedColorType, ImageEncoder};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Resolvers, Tree},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const ICON: &str = include_str!("../../icon.svg");
const SIDE: f32 = 1024.0;

/// Android's densities, as pixels for each of its units.
const DENSITIES: [(&str, f32); 5] = [
    ("mdpi", 1.0),
    ("hdpi", 1.5),
    ("xhdpi", 2.0),
    ("xxhdpi", 3.0),
    ("xxxhdpi", 4.0),
];

/// Every exported file, by its path in `packages`.
pub fn exports() -> Result<Vec<(String, Vec<u8>)>> {
    let square = Drawing::new(ICON, 1.0)?;
    // A Mac icon has a margin, which macOS expects its shadow and neighbors to have.
    let mac = Drawing::new(&with_corners(185.0 / 824.0), 824.0 / SIDE)?;
    let rounded_svg = with_corners(0.18);
    let rounded = Drawing::new(&rounded_svg, 1.0)?;
    // Android crops the layer to its middle two thirds, and may move it within that.
    let layer = Drawing::new(&mark_alone(), 72.0 / 108.0)?;

    let mut files = Vec::new();
    let mut add = |path: &str, bytes| files.push((path.to_owned(), bytes));

    for (name, pixels) in [
        ("AppIcon20x20@2x", 40),
        ("AppIcon20x20@3x", 60),
        ("AppIcon29x29@2x", 58),
        ("AppIcon29x29@3x", 87),
        ("AppIcon40x40@2x", 80),
        ("AppIcon40x40@3x", 120),
        ("AppIcon60x60@2x", 120),
        ("AppIcon60x60@3x", 180),
        ("AppIcon76x76@2x~ipad", 152),
        ("AppIcon83.5x83.5@2x~ipad", 167),
    ] {
        add(
            &format!("app-icon/exports/ios/{name}.png"),
            square.opaque_png(pixels)?,
        );
    }

    for (density, scale) in DENSITIES {
        let folder = format!("app-icon/exports/android/res/mipmap-{density}");
        add(
            &format!("{folder}/ic_launcher.webp"),
            rounded.webp((48.0 * scale) as u32)?,
        );
        add(
            &format!("{folder}/ic_launcher_foreground.webp"),
            layer.webp((108.0 * scale) as u32)?,
        );
    }

    add("app-icon/exports/macos/icon.icns", icns(&mac)?);
    add("app-icon/exports/windows/icon.ico", ico(&rounded)?);
    for pixels in [32, 128, 256, 512] {
        add(
            &format!("app-icon/exports/linux/{pixels}.png"),
            rounded.png(pixels)?,
        );
    }

    let web = "web/assets/icon";
    add(&format!("{web}/favicon.ico"), ico(&rounded)?);
    add(&format!("{web}/favicon.svg"), rounded_svg.into_bytes());
    add(
        &format!("{web}/apple-touch-icon.png"),
        square.opaque_png(180)?,
    );
    for pixels in [192, 512] {
        add(&format!("{web}/{pixels}.png"), rounded.png(pixels)?);
    }
    add(&format!("{web}/maskable.png"), square.opaque_png(512)?);

    Ok(files)
}

/// The icon with its corners cut, by a radius that is a fraction of its side.
fn with_corners(radius: f32) -> String {
    let radius = (radius * SIDE).round();
    replace(
        r#"<rect id="background""#,
        &format!(r#"<rect id="background" rx="{radius}""#),
    )
}

/// The icon without its background.
fn mark_alone() -> String {
    replace(
        r#"<rect id="background""#,
        r#"<rect id="background" display="none""#,
    )
}

fn replace(part: &str, with: &str) -> String {
    assert!(ICON.contains(part), "icon.svg has no {part}");
    ICON.replacen(part, with, 1)
}

struct Drawing {
    tree: Tree,
    /// How much of the image's side the icon takes up.
    size: f32,
}

impl Drawing {
    fn new(svg: &str, size: f32) -> Result<Self> {
        let tree = Tree::from_str(svg, &Options::default(), &Resolvers::default())?;
        Ok(Self { tree, size })
    }

    fn draw(&self, pixels: u32) -> Pixmap {
        let mut image = Pixmap::new(pixels, pixels).expect("an icon has a size");
        let side = pixels as f32;
        let scale = side * self.size / SIDE;
        let margin = side * (1.0 - self.size) / 2.0;
        let place = Transform::from_scale(scale, scale).post_translate(margin, margin);
        resvg::render(&self.tree, place, &mut image.as_mut());
        image
    }

    fn png(&self, pixels: u32) -> Result<Vec<u8>> {
        Ok(self.draw(pixels).encode_png()?)
    }

    /// Without an alpha channel, which Apple doesn't accept in an app's icon.
    fn opaque_png(&self, pixels: u32) -> Result<Vec<u8>> {
        let image = self.draw(pixels);
        let colors: Vec<u8> = image
            .pixels()
            .iter()
            .flat_map(|pixel| {
                assert_eq!(pixel.alpha(), 255, "the background has to cover the icon");
                [pixel.red(), pixel.green(), pixel.blue()]
            })
            .collect();
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png).write_image(
            &colors,
            pixels,
            pixels,
            ExtendedColorType::Rgb8,
        )?;
        Ok(png)
    }

    fn webp(&self, pixels: u32) -> Result<Vec<u8>> {
        let mut webp = Vec::new();
        WebPEncoder::new_lossless(&mut webp).write_image(
            &rgba(&self.draw(pixels)),
            pixels,
            pixels,
            ExtendedColorType::Rgba8,
        )?;
        Ok(webp)
    }
}

fn rgba(image: &Pixmap) -> Vec<u8> {
    image
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect()
}

fn ico(drawing: &Drawing) -> Result<Vec<u8>> {
    let mut icon = ico::IconDir::new(ico::ResourceType::Icon);
    for pixels in [16, 20, 24, 32, 40, 48, 64, 256] {
        let image = ico::IconImage::from_rgba_data(pixels, pixels, rgba(&drawing.draw(pixels)));
        icon.add_entry(ico::IconDirEntry::encode(&image)?);
    }
    let mut bytes = Cursor::new(Vec::new());
    icon.write(&mut bytes)?;
    Ok(bytes.into_inner())
}

fn icns(drawing: &Drawing) -> Result<Vec<u8>> {
    use icns::IconType::*;

    let mut icon = icns::IconFamily::new();
    for kind in [
        RGBA32_16x16,
        RGBA32_16x16_2x,
        RGBA32_32x32,
        RGBA32_32x32_2x,
        RGBA32_128x128,
        RGBA32_128x128_2x,
        RGBA32_256x256,
        RGBA32_256x256_2x,
        RGBA32_512x512,
        RGBA32_512x512_2x,
    ] {
        let pixels = kind.pixel_width();
        let colors = rgba(&drawing.draw(pixels));
        let image = icns::Image::from_data(icns::PixelFormat::RGBA, pixels, pixels, colors)?;
        icon.add_icon_with_type(&image, kind)?;
    }
    let mut bytes = Vec::new();
    icon.write(&mut bytes)?;
    Ok(bytes)
}
