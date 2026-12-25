//! Convert straight RGBA into Wayland's premultiplied native-endian ARGB.

pub fn write_argb(rgba: &[u8], output: &mut [u8]) {
    for (rgba, dest) in rgba.chunks_exact(4).zip(output.chunks_exact_mut(4)) {
        let alpha = u32::from(rgba[3]);
        let premul = |channel: u8| (u32::from(channel) * alpha / 255) as u8;
        let argb = (alpha << 24)
            | (u32::from(premul(rgba[0])) << 16)
            | (u32::from(premul(rgba[1])) << 8)
            | u32::from(premul(rgba[2]));
        dest.copy_from_slice(&argb.to_ne_bytes());
    }
}
