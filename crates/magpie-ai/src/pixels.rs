//! Decoding copied images for the models. Transparent pixels are often
//! stored as black, so dropping the alpha channel would turn dark text on a
//! transparent background into black on black: images are laid on white
//! instead, as documents and most apps show them.

use std::borrow::Cow;

use image::codecs::png::PngEncoder;
use image::{DynamicImage, ExtendedColorType, ImageEncoder as _, Rgb, RgbImage};

use crate::error::Result;

/// The background transparent pixels are laid on.
const BACKGROUND: u8 = u8::MAX;

/// An encoded image (PNG or any format `image` reads), opaque.
pub(crate) fn decode(encoded: &[u8]) -> Result<RgbImage> {
    Ok(opaque(image::load_from_memory(encoded)?))
}

/// An encoded image as a PNG without transparency: the same bytes when it
/// had none.
pub(crate) fn opaque_png(encoded: &[u8]) -> Result<Cow<'_, [u8]>> {
    let image = image::load_from_memory(encoded)?;
    if !image.color().has_alpha() {
        return Ok(Cow::Borrowed(encoded));
    }
    let image = opaque(image);
    let mut png = Vec::new();
    PngEncoder::new(&mut png).write_image(
        image.as_raw(),
        image.width(),
        image.height(),
        ExtendedColorType::Rgb8,
    )?;
    Ok(Cow::Owned(png))
}

fn opaque(image: DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.into_rgb8();
    }
    let rgba = image.into_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [red, green, blue, alpha] = rgba.get_pixel(x, y).0;
        let blend = |channel: u8| {
            let mixed = u16::from(channel) * u16::from(alpha)
                + u16::from(BACKGROUND) * u16::from(u8::MAX - alpha);
            // Rounded division by 255; the result never exceeds 255.
            u8::try_from((mixed + 127) / 255).unwrap_or(u8::MAX)
        };
        Rgb([blend(red), blend(green), blend(blue)])
    })
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    fn png(image: &RgbaImage) -> Vec<u8> {
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(
                image.as_raw(),
                image.width(),
                image.height(),
                ExtendedColorType::Rgba8,
            )
            .unwrap();
        png
    }

    #[test]
    fn transparent_pixels_become_white_and_opaque_ones_stay() {
        let mut image = RgbaImage::from_pixel(2, 1, Rgba([0, 0, 0, 0]));
        image.put_pixel(1, 0, Rgba([10, 20, 30, 255]));

        let decoded = decode(&png(&image)).unwrap();

        assert_eq!(decoded.get_pixel(0, 0).0, [255, 255, 255]);
        assert_eq!(decoded.get_pixel(1, 0).0, [10, 20, 30]);
    }

    #[test]
    fn half_transparent_pixels_blend_with_white() {
        let image = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 128]));

        let decoded = decode(&png(&image)).unwrap();

        assert_eq!(decoded.get_pixel(0, 0).0, [127, 127, 127]);
    }

    #[test]
    fn an_image_without_transparency_is_passed_as_it_is() {
        let mut png = Vec::new();
        let image = RgbImage::from_pixel(1, 1, Rgb([1, 2, 3]));
        PngEncoder::new(&mut png)
            .write_image(image.as_raw(), 1, 1, ExtendedColorType::Rgb8)
            .unwrap();

        assert!(matches!(opaque_png(&png).unwrap(), Cow::Borrowed(_)));
    }
}
