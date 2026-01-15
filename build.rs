use std::{fs, path::Path};

fn main() {
    let src = "./node_modules/@ffmpeg/ffmpeg/dist/esm";
    let dest = "assets";
    fs::create_dir_all(dest).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let filename = path.file_name().unwrap();
            fs::copy(&path, Path::new(dest).join(filename)).unwrap();
        }
    }
}