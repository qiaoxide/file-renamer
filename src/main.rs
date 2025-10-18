mod renamer;
mod rules;

use renamer::FileRenamer;
use rules::RenameRule;
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 5 {
        eprintln!("Usage: {} -d <directory> -r <rule> [-R] [-p]", args[0]);
        eprintln!("Please specify the directory with -d/--directory and the rule with -r/--rule");
        return;
    }

    let mut directory = "".to_string();
    let mut rule_str = "".to_string();
    let mut recursive = false;
    let mut preview_mode = false;  // 是否明确指定了预览模式

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-d" | "--directory" => {
                if i + 1 < args.len() {
                    directory = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("Missing value for -d/--directory");
                    return;
                }
            }
            "-r" | "--rule" => {
                if i + 1 < args.len() {
                    rule_str = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("Missing value for -r/--rule");
                    return;
                }
            }
            "-R" | "--recursive" => {
                recursive = true;
                i += 1;
            }
            "-p" | "--preview" => {
                preview_mode = true;
                i += 1;
            }
            _ => {
                eprintln!("Unknown argument: {}", args[i]);
                return;
            }
        }
    }

    if directory.is_empty() {
        eprintln!("Directory is required. Please specify the directory with -d/--directory");
        return;
    }

    if rule_str.is_empty() {
        eprintln!("Rule is required. Please specify the rule with -r/--rule");
        return;
    }

    // 解析重命名规则
    let rule = if rule_str.starts_with("prefix=") {
        let prefix = rule_str.strip_prefix("prefix=").unwrap().to_string();
        RenameRule::AddPrefix(prefix)
    } else if rule_str.starts_with("suffix=") {
        let suffix = rule_str.strip_prefix("suffix=").unwrap().to_string();
        RenameRule::AddSuffix(suffix)
    } else if rule_str.starts_with("replace=") {
        let parts: Vec<&str> = rule_str
            .strip_prefix("replace=")
            .unwrap()
            .split("->")
            .collect();
        if parts.len() == 2 {
            RenameRule::Replace {
                from: parts[0].to_string(),
                to: parts[1].to_string(),
            }
        } else {
            eprintln!("Invalid replace rule format. Use 'replace=old->new'");
            return;
        }
    } else if rule_str.starts_with("sequence=") {
        let prefix = rule_str.strip_prefix("sequence=").unwrap().to_string();
        RenameRule::Sequence { prefix }
    } else if rule_str == "toupper" {
        RenameRule::ToUpper
    } else if rule_str == "tolower" {
        RenameRule::ToLower
    } else if rule_str.starts_with("remove-spaces=") {
        let replacement = rule_str.strip_prefix("remove-spaces=").unwrap().to_string();
        RenameRule::RemoveSpaces { replacement }
    } else {
        eprintln!("Unsupported rule: {}", rule_str);
        return;
    };

    // 如果明确指定了预览模式，则只运行预览
    if preview_mode {
        println!("Running in preview mode:");
        let renamer = FileRenamer::new(directory, rule, recursive, true);
        if let Err(e) = renamer.run() {
            eprintln!("Error running preview: {}", e);
            return;
        }
        println!("\nTo actually rename the files, run the command without the -p/--preview flag.");
        return;
    }

    // 如果没有明确指定预览模式，则先显示预览再询问用户是否要执行实际重命名
    println!("Preview of changes that will be made:");
    let preview_renamer = FileRenamer::new(directory.clone(), rule.clone(), recursive, true);
    if let Err(e) = preview_renamer.run() {
        eprintln!("Error running preview: {}", e);
        return;
    }

    // 然后询问用户是否要执行实际重命名
    println!("\nWARNING: You are about to actually rename files!");
    println!("This operation cannot be undone. Are you sure you want to continue? (y/N)");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let input = input.trim().to_lowercase();
    if input != "y" && input != "yes" {
        println!("Operation cancelled.");
        return;
    }

    // 执行实际重命名
    println!("Renaming files...");
    let renamer = FileRenamer::new(directory, rule, recursive, false);
    if let Err(e) = renamer.run() {
        eprintln!("Error running renamer: {}", e);
    }
}