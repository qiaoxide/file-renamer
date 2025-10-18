use std::path::Path;

#[derive(Clone)]
pub enum RenameRule {
    AddPrefix(String),
    AddSuffix(String),
    Replace { from: String, to: String },
    Sequence { prefix: String },
    ToUpper,
    ToLower,
    RemoveSpaces { replacement: String },
}

impl RenameRule {
    pub fn apply(&self, original_name: &str) -> String {
        match self {
            RenameRule::AddPrefix(prefix) => format!("{}{}", prefix, original_name),
            RenameRule::AddSuffix(suffix) => {
                if let Some((name, ext)) = split_filename(original_name) {
                    format!("{}{}{}", name, suffix, ext)
                } else {
                    original_name.to_string() + suffix
                }
            },
            RenameRule::Replace { from, to } => original_name.replace(from, to),
            RenameRule::Sequence { prefix: _prefix } => {
                // 序列号需要在使用时结合索引
                original_name.to_string()
            },
            RenameRule::ToUpper => original_name.to_uppercase(),
            RenameRule::ToLower => original_name.to_lowercase(),
            RenameRule::RemoveSpaces { replacement } => {
                original_name.replace(' ', replacement)
            },
        }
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