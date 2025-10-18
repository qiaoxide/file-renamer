use std::fs;
use std::path::Path;
use crate::rules::RenameRule;

pub struct FileRenamer {
    directory: String,
    rule: RenameRule,
    recursive: bool,
    preview: bool,
}

impl FileRenamer {
    pub fn new(directory: String, rule: RenameRule, recursive: bool, preview: bool) -> Self {
        Self {
            directory,
            rule,
            recursive,
            preview,
        }
    }

    pub fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.process_directory(Path::new(&self.directory), 1)?;
        Ok(())
    }

    fn process_directory(&self, dir: &Path, start_index: usize) -> Result<usize, Box<dyn std::error::Error>> {
        let mut index = start_index;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            // 检查是否为隐藏文件（以点开头的文件）
            if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                if file_name.starts_with('.') {
                    // 跳过隐藏文件
                    continue;
                }
            }

            if path.is_file() {
                index = self.process_file(&path, index)?;
            } else if path.is_dir() && self.recursive {
                index = self.process_directory(&path, index)?;
            }
        }
        Ok(index)
    }

    fn process_file(&self, file_path: &Path, index: usize) -> Result<usize, Box<dyn std::error::Error>> {
        if let Some(file_name) = file_path.file_name().and_then(|n| n.to_str()) {
            let new_name = match &self.rule {
                RenameRule::Sequence { prefix } => {
                    if let Some((_name, ext)) = split_filename(file_name) {
                        format!("{}{:03}{}", prefix, index, ext)
                    } else {
                        format!("{}{:03}", prefix, index)
                    }
                },
                _ => self.rule.apply(file_name),
            };

            if new_name != file_name {
                let new_path = file_path.parent().unwrap().join(new_name);
                if self.preview {
                    println!("Preview: {} -> {}", file_path.display(), new_path.display());
                } else {
                    // 检查目标文件是否已存在
                    if new_path.exists() {
                        eprintln!("Error: Target file {} already exists.", new_path.display());
                    } else {
                        fs::rename(file_path, &new_path)?;
                        println!("Renamed: {} -> {}", file_path.display(), new_path.display());
                    }
                }
            }
        }
        Ok(index + 1)
    }
}

// 辅助函数：分离文件名和扩展名
fn split_filename(filename: &str) -> Option<(String, String)> {
    let path = Path::new(filename);
    let name = path.file_stem()?.to_str()?.to_string();
    let ext = path.extension();
    
    if let Some(ext) = ext {
        if let Some(ext_str) = ext.to_str() {
            return Some((name, format!(".{}", ext_str)));
        }
    }
    
    Some((name, "".to_string()))
}