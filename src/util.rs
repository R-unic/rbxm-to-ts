use std::fs::DirEntry;

pub fn rbxm_name(rbxm_file: &DirEntry) -> String {
    rbxm_file.file_name().to_str().unwrap().replace(".rbxm", "")
}

pub fn rbxm_type_name(rbxm_file: &DirEntry) -> String {
    to_pascal_case(&rbxm_name(rbxm_file))
}

pub fn to_pascal_case(input: &str) -> String {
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
