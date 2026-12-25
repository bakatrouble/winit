#[path = "../src/platform_impl/linux/wayland/types/icon_pixels.rs"]
mod icon_pixels;

#[test]
fn alpha_is_premultiplied_and_stored_as_native_argb() {
    let mut output = [0; 8];
    icon_pixels::write_argb(&[255, 128, 64, 128, 10, 20, 30, 0], &mut output);
    assert_eq!(&output[..4], &0x80804020u32.to_ne_bytes());
    assert_eq!(&output[4..], &0u32.to_ne_bytes());
}
