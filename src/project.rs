use crate::data::{HeaderStack, Language, PartOfSpeech, ProjectV0};
use crate::{error, unwrap_ans, validate_name};
use inquire::validator::ErrorMessage::Custom;
use inquire::validator::Validation::{Invalid, Valid};
use inquire::{Confirm, CustomType, MultiSelect, Select, Text};
use std::collections::HashMap;

pub(crate) fn project_menu<'a>(project : &'a mut ProjectV0, project_path : &String, header : &mut HeaderStack) -> bool {
    header.print();
    let mut names = project.get_language_names();
    names.append(&mut vec!["<delete language>", "<new language>", "\\b"]);
    let name = unwrap_ans(Select::new("Select a language to modify", names).prompt());
    match name {
        "\\b" => {
            project.save(project_path);
            return true
        },
        "<delete language>" => {
            header.print_with("delete language");
            let validator = |input : &str| {
                if input == "\\b" { return Ok(Valid) }
                else if project.get_language_names().contains(&input) { return Ok(Valid)  }
                else { Ok(Invalid(Custom(format!("language with name '{}' does not exist", input))) ) }
            };
            let name = unwrap_ans(Text::new("Manually enter the name of the language: ").with_validator(validator).prompt());
            if name == "\\b" { return false }
            let yn = unwrap_ans(Confirm::new(&format!("{} will be permanently deleted. Proceed?", name)).prompt());
            if yn {
                project.remove_language(&name);
            }
        }
        "<new language>" => {
            header.print_with("new language");
            let name = unwrap_ans(Text::new("Enter the name for the language: ").with_validator(validate_name).prompt());
            if name == "\\b" { return false }
            let potentials: Vec<String> = project.get_language_names_owned();
            let parents = {
                if potentials.is_empty() {
                    vec![]
                } else {
                    unwrap_ans(MultiSelect::new("Select parent languages:", potentials.clone()).prompt())
                }
            };
            let potentials: Vec<String> = potentials.into_iter().filter(|p| !parents.contains(p)).collect();
            let daughters = {
                if potentials.is_empty() {
                    vec![]
                } else {
                    unwrap_ans(MultiSelect::new("Select daughter languages:", potentials.clone()).prompt())
                }
            };
            let lang = Language::new(name.clone(), parents, daughters, HashMap::new(), HashMap::new());
            project.add_language(lang);
        }
        name => {
            let name = name.to_string();
            header.push(&name);
            let mut lang = project.steal_language(name.clone());
            while !language_menu(&mut lang, header) {
                lang = project.save_with_lang(project_path, lang);
            }
            project.add_language(lang);
            header.pop();
        }
    }
    project.save(project_path);
    false
}

pub(crate) fn language_menu(lang : &mut Language, header : &mut HeaderStack) -> bool {
    header.print();
    let mut opts = vec!["parts of speech", "settings", "\\b"];
    if lang.has_poses() {
        opts.insert(0, "dictionary");
    }
    let choice = unwrap_ans(Select::new("Choose an action:", opts).prompt());
    match choice {
        "\\b" => return true,
        "dictionary" => {}
        "parts of speech" => {
            header.push("parts of speech");
            while !choose_pos_menu(lang, header) {}
            header.pop();
        }
        "settings" => {}
        c => error(&format!("found unknown language menu option: {}", c), "[no error info]")
    }
    false
}

fn choose_pos_menu(lang: &mut Language, header : &mut HeaderStack) -> bool {
    header.print();
    let mut pos_names: Vec<&str> = lang.get_pos_names();
    pos_names.append(&mut vec!["<add part of speech>", "<delete part of speech>", "\\b"]);
    let choice = unwrap_ans(Select::new("Choose a part of speech to modify", pos_names).prompt());
    match choice {
        "\\b" => return true,
        "<add part of speech>" => {
            header.print_with("add part of speech");
            let name = unwrap_ans(Text::new("Enter name for the part of speech:").with_validator(validate_name).prompt());
            if name == "\\b" { return false }
            let short_name = unwrap_ans(Text::new("Enter short name for the part of speech:").with_validator(validate_name).prompt());
            if short_name == "\\b" { return false }
            let mut classes = HashMap::new();
            while unwrap_ans(Confirm::new("add class?").prompt()) {
                let class_name = unwrap_ans(Text::new("Enter name of class:").with_validator(validate_name).prompt());
                if class_name == "\\b" { return false }
                let number_validator = |i : &u32| {
                    if i > &0 {
                        Ok(Valid)
                    } else {
                        Ok(Invalid("number cannot be 0".into()))
                    }
                };
                let dimension_count = unwrap_ans(CustomType::<u32>::new("Enter number of declensions").with_validator(number_validator).with_error_message("please enter a non-negative number without decimals").prompt());
                let mut dimensions = Vec::new();
                for i in 1..=dimension_count {
                    let dimension_name = unwrap_ans(Text::new(&format!("Enter name of dimension ({}/{}):", i, dimension_count)).with_validator(validate_name).prompt());
                    if dimension_name == "\\b" { return false }
                    dimensions.push(dimension_name);
                }
                classes.insert(class_name, dimensions);
            }
            let pos = PartOfSpeech::new(name, short_name, classes);
            lang.add_pos(pos);
        }
        "<delete part of speech>" => {
            let validator = |input : &str| {
                if input == "\\b" { return Ok(Valid) }
                else if lang.get_pos_names().contains(&input) { return Ok(Valid)  }
                else { Ok(Invalid(Custom(format!("part of speech with name '{}' does not exist", input))) ) }
            };
            let name = unwrap_ans(Text::new("Manually enter the name of the part of speech: ").with_validator(validator).prompt());
            if name == "\\b" { return false }
            let yn = unwrap_ans(Confirm::new(&format!("{} will be permanently deleted. Proceed?", name)).prompt());
            if yn {
                lang.remove_pos(name);
            }
        }
        p => {
            let pos = lang.get_pos(&String::from(p));
            header.push(pos.name());
            while !pos_menu(pos, header) {}
            header.pop()
        }

    }


    false
}

fn pos_menu(pos: &mut PartOfSpeech, header: &mut HeaderStack) -> bool {
    header.print();

    true
}
