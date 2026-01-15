use std::process::Command;
use std::path::Path;
use std::fs;
use uuid::Uuid;

pub fn process_conversion(input_data: Vec<u8>, input_name: &str, target: &str) -> Result<Vec<u8>, String> {
    let input_ext = Path::new(input_name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let temp_dir = std::env::temp_dir();
    let input_path = temp_dir.join(format!("{}.{}", Uuid::new_v4(), input_ext));
    let output_path = temp_dir.join(format!("{}.{}", Uuid::new_v4(), target));

    // Write input to temp file
    fs::write(&input_path, input_data).map_err(|e| e.to_string())?;

    // --- THE 30-FORMAT DISPATCHER ---
    let result = match (input_ext.as_str(), target) {
        // 1. FFmpeg Pool: Audio/Video conversions
        ("mp4"|"mkv"|"mov"|"avi"|"mp3"|"wav"|"flac", "mp3"|"wav"|"flac"|"ogg"|"mp4"|"mkv"|"mov"|"avi") => {
            Command::new("ffmpeg")
                .args(["-y", "-i", input_path.to_str().unwrap(), output_path.to_str().unwrap()])
                .status()
        },

        // 2. Pandoc Pool: Markdown and simple HTML/Docx
        ("md", "pdf"|"html"|"docx") | ("html", "md") | ("docx", "md") => {
            Command::new("pandoc")
                .args([input_path.to_str().unwrap(), "-o", output_path.to_str().unwrap()])
                .status()
        },

        // 3. Soffice (LibreOffice) Pool: Heavy document conversions
        ("docx"|"doc"|"xls"|"pptx"|"odt"|"html"|"csv"|"pdf", "pdf"|"docx"|"txt") => {
            Command::new("soffice")
                .args([
                    "--headless", 
                    "--convert-to", 
                    target, 
                    "--outdir", 
                    temp_dir.to_str().unwrap(), 
                    input_path.to_str().unwrap()
                ])
                .status()
        },

        _ => return Err(format!("No conversion path found for {} -> {}", input_ext, target)),
    };

    // --- WRAP UP AND CLEANUP ---
    match result {
        Ok(status) if status.success() => {
            let final_output = if output_path.exists() {
                output_path.clone()
            } else {
                temp_dir.join(format!("{}.{}", input_path.file_stem().unwrap().to_str().unwrap(), target))
            };

            let data = fs::read(&final_output).map_err(|e| e.to_string())?;
            fs::remove_file(&input_path).ok();
            fs::remove_file(&final_output).ok();
            Ok(data)
        }
        _ => {
            fs::remove_file(&input_path).ok();
            Err("The conversion command failed to execute correctly.".to_string())
        }
    }
}
