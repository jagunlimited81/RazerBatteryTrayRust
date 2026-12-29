use std::{
    env,
    fs::File,
    io::{BufReader, Write},
    path::PathBuf,
};

fn main() {
    println!("cargo:rerun-if-changed=icons");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icons.argb");
    let mut output = File::create(output).unwrap();
    for suffix in ["", "_c"] {
        for level in 0..=100 {
            let path = format!("icons/bat_{level}{suffix}.png");
            let file = File::open(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
            let mut reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
            let mut pixels = [0; 32 * 32 * 4];
            let info = reader.next_frame(&mut pixels).unwrap();
            assert_eq!((info.width, info.height), (32, 32), "{path}");
            assert_eq!(info.color_type, png::ColorType::Rgba, "{path}");
            assert_eq!(info.bit_depth, png::BitDepth::Eight, "{path}");
            // StatusNotifierItem expects ARGB in network byte order.
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel.rotate_right(1);
            }
            output.write_all(&pixels).unwrap();
        }
    }
}
