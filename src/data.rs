use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::fs::File;
use serde::de::{Error as DeError};
use serde::{Deserialize, Serialize, Serializer};
use serde::ser::SerializeStruct;
use serde_json::{Map, Value};
use crate::clear_screen;

pub(crate) enum ProjectFile {
    V0(ProjectV0)
}

impl<'d> Deserialize<'d> for ProjectFile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where D: serde::Deserializer<'d> {
        let mut map: Map<String, Value> = Map::deserialize(deserializer)?;
        let version = map.remove("version").ok_or_else(|| DeError::custom("missing version"))?;
        let version : u32 = serde_json::from_value(version).map_err(|v| DeError::custom(format!("invalid version: {}", v)))?;
        let val = Value::Object(map);
        Ok(match version {
            0 => ProjectFile::V0(serde_json::from_value(val).map_err(|_| DeError::custom("failed to deserialize V0 struct"))?),
            v => return Err(DeError::custom(format!("unsupported version: {}", v))),
        })
    }
}

#[derive(Deserialize)]
pub(crate) struct ProjectV0 {
    name: String,
    languages: HashMap<String, Language>,
}

impl Serialize for ProjectV0 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer {
        let mut state = serializer.serialize_struct("ProjectV0", 3)?;
        state.serialize_field("version", &0)?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("languages", &self.languages)?;
        state.end()
    }
}

impl ProjectV0 {
    pub(crate) fn save(&self, project_path: &String) {
        let file = File::create(project_path).unwrap();
        serde_json::to_writer(file, &self).unwrap();
    }
    
    pub(crate) fn save_with_lang(&mut self, project_path: &String, lang : Language) -> Language {
        let name = lang.name.clone();
        self.add_language(lang);
        self.save(project_path);
        self.languages.remove(&name).unwrap()
    }

    pub(crate) fn name(&self) -> &String {
        &self.name
    }

    pub(crate) fn get_language(&mut self, name: &String) -> Option<&mut Language> {
        self.languages.get_mut(name)
    }

    pub(crate) fn get_language_names(&self) -> Vec<&str> {
        self.languages.keys().map(String::as_str).collect()
    }

    pub(crate) fn get_language_names_owned(&self) -> Vec<String> {
        self.languages.keys().map(String::clone).collect()
    }

    pub(crate) fn add_language(&mut self, lang : Language) {
        self.languages.insert(lang.name.clone(), lang);
    }
    
    pub(crate) fn remove_language(&mut self, name : &String) {
        self.languages.remove(name);
    }
    
    pub(crate) fn steal_language(&mut self, name : String) -> Language {
        self.languages.remove(&name).unwrap()
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Language {
    name: String,
    parent_languages: Vec<String>,
    daughter_languages: Vec<String>,
    pos: HashMap<String, PartOfSpeech>,
    dictionary: HashMap<String, Word>,
}

impl Language {
    pub(crate) fn new(name: String, parent_languages: Vec<String>, daughter_languages: Vec<String>, pos: HashMap<String, PartOfSpeech>, dictionary: HashMap<String, Word>) -> Self {
        Self { name, parent_languages, daughter_languages, pos, dictionary }
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    
    pub(crate) fn get_pos(&mut self, name: &String) -> &mut PartOfSpeech {
        self.pos.get_mut(name).unwrap()
    }

    pub(crate) fn get_pos_names(&self) -> Vec<&str> {
        self.pos.keys().map(String::as_str).collect()
    }
    
    pub(crate) fn add_pos(&mut self, pos : PartOfSpeech) {
        self.pos.insert(pos.name.clone(), pos);
    }

    pub(crate) fn remove_pos(&mut self, name : String) {
        self.pos.remove(&name);
    }

    pub(crate) fn has_poses(&self) -> bool {
        !self.pos.is_empty()
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Word {
    spelling: String,
    etymology: Vec<(String, String)>, //(word, language)
    meaning: Vec<(String, PartOfSpeech)>
}

#[derive(Serialize, Deserialize)]
pub(crate) struct PartOfSpeech {
    name: String,
    short_name: String,
    classes: HashMap<String, Vec<String>>,
}

impl PartOfSpeech {
    pub fn new(name: String, short_name: String, classes: HashMap<String, Vec<String>>) -> Self {
        Self { name, short_name, classes }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Display for PartOfSpeech {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl ProjectFile {
    pub(crate) fn new_latest(name: String) -> ProjectFile {
        ProjectFile::V0(ProjectV0 { name, languages: HashMap::new() })
    }

    pub(crate) fn name(&self) -> &String {
        match &self {
            ProjectFile::V0(p) => &p.name
        }
    }

    pub(crate) fn to_latest<'a>(self) -> ProjectV0 {
        match self {
            ProjectFile::V0(v) => v
        }
    }
}

pub(crate) struct HeaderStack {
    stack : Vec<String>,
    temp : Option<String>,
}

impl HeaderStack {
    pub(crate) fn new() -> HeaderStack {
        HeaderStack { stack: Vec::new(), temp: None }
    }

    pub(crate) fn push(&mut self, val : &str) {
        self.stack.push(val.to_string());
    }

    pub(crate) fn print_with(&mut self, temp : &str) {
        self.temp.replace(temp.to_string());
        self.print();
        self.temp = None;
    }

    pub(crate) fn pop(&mut self) {
        self.stack.pop();
    }

    pub(crate) fn print(&mut self) {
        clear_screen();
        println!("{}", self);
    }
}

impl Display for HeaderStack {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "-----")?;
        for i in 0..self.stack.len() {
            write!(f, "{}", self.stack[i])?;
            if i + 1 < self.stack.len() {
                write!(f, " >> ")?;
            }
        }
        if let Some(temp) = &self.temp {
            write!(f, " <| {}", temp)?;
        }
        writeln!(f, "\n-----\n")?;
        Ok(())
    }
}