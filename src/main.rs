use std::{
    env,
    fs::{self, DirEntry, OpenOptions},
    io::Error,
    path::Path,
    process::exit,
};

use librojo::{Project, ProjectNode};
use memofs::Vfs;
use rbx_binary::Deserializer;

use crate::writer::Writer;

mod writer;

fn to_pascal_case(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }

    let mut chars = input.chars().peekable();
    let mut is_pascal = true;
    let mut has_lowercase = false;
    let mut has_uppercase = false;
    let mut has_separator = false;
    while let Some(c) = chars.next() {
        if c == '_' || c == '-' || c == ' ' {
            is_pascal = false;
            has_separator = true;
            break;
        }
        if c.is_lowercase() {
            has_lowercase = true;
        }
        if c.is_uppercase() {
            has_uppercase = true;
        }
    }

    if is_pascal && has_uppercase {
        return input.to_string();
    }

    if !has_separator && !input.contains(|c: char| !c.is_alphanumeric()) {
        let first_char = input.chars().next().unwrap();
        if first_char.is_uppercase() && (has_lowercase || !has_uppercase) {
            return input.to_string();
        }
    }

    if !has_separator && !has_lowercase && !input.contains(char::is_lowercase) {
        return input.to_string();
    }

    let mut result = String::new();
    let mut capitalize_next = true;
    for c in input.chars() {
        if c.is_alphanumeric() {
            if capitalize_next {
                result.extend(c.to_uppercase());
                capitalize_next = false;
            } else {
                result.extend(c.to_lowercase());
            }
        } else {
            capitalize_next = true;
        }
    }

    result
}

pub fn check_tree(project: &Project, output_path: &str) -> Result<(), Error> {
    for (name, child) in &project.tree.children {
        check_node("./", output_path, name, child)?;
    }
    Ok(())
}

fn check_node(root: &str, output_root: &str, name: &str, node: &ProjectNode) -> Result<(), Error> {
    let output_dir = &(output_root.to_owned() + "/" + &to_pascal_case(name));
    for (name, child) in &node.children {
        check_node(root, output_dir, name, child)?;
    }
    if node.path.is_none() {
        return Ok(());
    }

    let path = root.to_owned() + node.path.as_ref().unwrap().path().to_str().unwrap();
    let path_reader = Path::new(&path);
    if path_reader.is_dir() {
        let rbxm_files: Vec<DirEntry> = path_reader
            .read_dir()?
            .map(|f| f.unwrap())
            .filter(|f| f.path().extension().is_some_and(|ext| ext == "rbxm"))
            .collect();

        if rbxm_files.is_empty() {
            return Ok(());
        }

        let output_path = output_root.to_owned() + ".d.ts";
        println!("Writing {}...", output_path);
        if let Some(parent) = Path::new(&output_path).parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&output_path)
            .expect(&format!("failed to open output file {}", output_path));

        for rbxm_file in rbxm_files {
            let input = fs::read(rbxm_file.path())?;
            let deserializer = Deserializer::new();
            let dom = match deserializer.deserialize(input.as_slice()) {
                Ok(model) => model,
                Err(err) => panic!("deserialization error: {}", err),
            };

            let mut writer = Writer::new(&mut output, &dom);
            for &referent in dom.root().children() {
                let child = dom.get_by_ref(referent).unwrap();
                let name = rbxm_file.file_name().to_str().unwrap().replace(".rbxm", "");
                writer
                    .write_instance(child, &to_pascal_case(&name))
                    .expect("failed to write instance");
            }
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("Usage: {} <output>", args[0]);
        exit(1);
    }

    let output_path = &args[1];
    if !Path::new(output_path).is_dir() {
        panic!("output path must be a directory");
    }

    let vfs = Vfs::new_default();
    let project = Project::load_fuzzy(&vfs, Path::new("./"))
        .expect("failed to load rojo project")
        .expect("could not find rojo project");

    check_tree(&project, output_path).expect("failed to utilize project tree");
}
