use std::{
    env,
    fs::{self, File},
    process::exit,
};

use rbx_binary::Deserializer;

use crate::writer::Writer;

mod writer;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        println!("Usage: {} <rbxm> <output>", args[0]);
        exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];
    let input = fs::read(input_path).expect("failed to read rbxm file");
    let mut output = File::create(output_path).expect("failed to create output file");
    let deserializer = Deserializer::new();
    let dom = match deserializer.deserialize(input.as_slice()) {
        Ok(model) => model,
        Err(err) => panic!("deserialization error: {}", err),
    };

    let mut writer = Writer::new(&mut output, &dom);
    for &referent in dom.root().children() {
        let child = dom.get_by_ref(referent).unwrap();
        writer.write_instance(child).unwrap();
    }
}
