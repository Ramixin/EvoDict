mod project;
mod data;

use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::io::{Error as IoError, Write};
use inquire::error::InquireResult;
use inquire::{Select, Text};
use inquire::validator::Validation;
use inquire::validator::Validation::{Invalid, Valid};
use serde::{Deserialize, Serialize};
use serde::de::{DeserializeOwned, StdError};
use serde_json::{Value, from_value};
use crate::data::{HeaderStack, ProjectFile};

fn main() {
    fancy_title();
    println!("Welcome!");
    pause();
    let mut header = HeaderStack::new();
    header.push("Main Menu");
    while !main_menu(&mut header) {}
    clear_screen();
    fancy_title();
    println!("Exited Successfully");
    pause();
}

fn fancy_title() {
    println!(r#"
     _____            ____  _      _    __     ___   ___
    | ____|_   _____ |  _ \(_) ___| |_  \ \   / / | / _ \
    |  _| \ \ / / _ \| | | | |/ __| __|  \ \ / /| || | | |
    | |___ \ V / (_) | |_| | | (__| |_    \ V / | || |_| |
    |_____| \_/ \___/|____/|_|\___|\__|    \_/  |_(_)___/
    "#);
}

fn main_menu(header: &mut HeaderStack) -> bool {
    header.print();
    let mut init_file : InitFile = load_default("./init.json".to_string(), "init json");
    let projects = &mut init_file.projects;
    let keys = projects.keys().clone();
    let mut project_names: Vec<&str> = keys.map(String::as_str).collect::<Vec<&str>>();
    project_names.append(&mut vec!["<new project>", "<locate project>", "<exit>"]);
    let project_name = unwrap_ans(Select::new("Select a project:", project_names).prompt()).to_string();
    let (project, project_path) : (ProjectFile, String) =
        match project_name.as_str() {
            "<exit>" => return true,
            "<locate project>" => {
                header.print_with("locate project");
                let path_vali = |input : &str| {
                    if input == "\\b" { Ok(Valid) }
                    else if fs::exists(input).is_ok_and(|v| v) { Ok(Valid) }
                    else { Ok(Invalid("file not found".into())) }
                };
                let path = unwrap_ans(Text::new("enter project json file path:").with_validator(path_vali).prompt());
                if path == "\\b" {
                    return false
                }
                let proj : ProjectFile = match load_result(path.clone()) {
                    Ok(v) => v,
                    Err(e) => error(&format!("failed to load project '{}'", path.clone()), e)
                };
                projects.insert(proj.name().clone(), path.clone());
                init_file.save();
                (proj, path)
            }
            "<new project>" => {
                header.print_with("new project");
                let name = unwrap_ans(Text::new("enter project name:").with_validator(validate_name).prompt());
                if name == "\\b" {
                    return false
                }
                let path_vali = |input : &str| {
                    if input == "\\b" { Ok(Valid) }
                    else if fs::exists(input).is_ok_and(|v| !v) { Ok(Valid) }
                    else { Ok(Invalid("file already exists".into())) }
                };
                let path = unwrap_ans(Text::new("enter project json file path:").with_validator(path_vali).prompt());
                if path == "\\b" {
                    return false
                }
                let proj : ProjectFile = ProjectFile::new_latest(name);
                projects.insert(proj.name().clone(), path.clone());
                init_file.save();
                (proj, path)
            }
            name => {
                let project_path = projects.get(name).unwrap().clone();
                let project = match load_result::<ProjectFile>(project_path.clone()) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("failed to load file '{}' due to {}. Removing from projects list", project_path.clone(), e);
                        pause();
                        projects.remove(name);
                        init_file.save();
                        return false
                    }
                };
                (project, project_path.clone())
            }
        };
    header.push(project.name());
    let mut latest = project.to_latest();
    while !project::project_menu(&mut latest, &project_path, header) {}
    header.pop();
    false
}

#[derive(Serialize, Deserialize)]
struct InitFile {
    projects: HashMap<String, String>,
}

impl Default for InitFile {
    fn default() -> Self {
        InitFile { projects: HashMap::new() }
    }
}

impl InitFile {
    fn save(&self) {
        let file = File::create("./init.json").unwrap();
        serde_json::to_writer(file, &self).unwrap();
    }
}

fn validate_name(name : &str) -> Result<Validation, Box<(dyn StdError + Send + Sync + 'static)>> {
    if name.starts_with("\\") {
        if name == "\\b" { Ok(Valid) }
        else { Ok(Invalid("name cannot start with \\".into())) }
    }
    else if !name.contains("<") && !name.contains(">") { Ok(Valid) }
    else { Ok(Invalid("name cannot contain '<' or '>'".into())) }
}

fn unwrap_ans<T>(result : InquireResult<T>) -> T {
    match result {
        Ok(v) => v,
        Err(e) => error("failed to decode answer", e)
    }
}

fn load_default<T : DeserializeOwned + Default>(path : String, debug_name : &str) -> T {
    let json = match load_json(path.clone()) {
        Ok(v) => v,
        Err(_) => return T::default(),
    };
    match from_value::<T>(json) {
        Ok(v) => v,
        Err(e) => error(&format!("{} '{}'", "failed to load object", debug_name), e)
    }
}

fn load_result<T : DeserializeOwned>(path : String) -> Result<T, String> {
    let json = load_json(path.clone()).map_err(|e| e.to_string())?;
    from_value::<T>(json).map_err(|err| err.to_string())
}

fn load_json(path : String) -> Result<Value, IoError> {
    let file : File = match File::open(path.clone()) {
        Ok(v) => v,
        Err(e) => return Err(e)
    };
    match serde_json::from_reader::<File, Value>(file) {
        Ok(v) => Ok(v),
        Err(e) => error(&format!("{} '{}'", "failed to read json", path), e)
    }

}

fn pause() {
    println!("press ENTER to continue");
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

fn clear_screen() {
    match clearscreen::clear() {
        Ok(_) => {}
        Err(e) => error("failed to clear screen", e)
    }
}

fn error<E : ToString>(msg: &str, error: E) -> ! {
    eprintln!("[ERROR] {}: {}", msg, error.to_string());
    std::process::exit(1);
}