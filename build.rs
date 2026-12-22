use std::{env, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("brand.ico");
    // Five rounded signal bars over a violet tile, shared by Explorer and the app.
    let tile = image::RgbaImage::from_fn(256, 256, |x, y| {
        let (u, v) = (x as f32 / 256., y as f32 / 256.);
        let edge = ((u - 0.5).abs() - 0.26)
            .max(0.)
            .hypot(((v - 0.5).abs() - 0.26).max(0.));
        let alpha = ((0.24 - edge) * 256.).clamp(0., 1.);
        let t = 0.4 * u + 0.6 * v;
        let mut rgb = [
            (66. + 70. * t) as u8,
            (144. - 84. * t) as u8,
            255,
            (alpha * 255.) as u8,
        ];
        for (i, h) in [0.05, 0.17, 0.27, 0.12, 0.045].into_iter().enumerate() {
            if (u - 0.20 - 0.15 * i as f32).hypot(((v - 0.5).abs() - h).max(0.)) < 0.046 {
                rgb = [255; 4]
            }
        }
        image::Rgba(rgb)
    });
    tile.save(&path).unwrap();
    let mut res = winresource::WindowsResource::new();
    res.set_icon(path.to_str().unwrap())
        .set("ProductName", "Better Steam RPC")
        .set("FileDescription", "Better Steam RPC");
    if env::var("TARGET").unwrap().ends_with("gnullvm") {
        res.set_windres_path("windres").set_ar_path("llvm-ar");
    }
    res.compile().unwrap();
}
