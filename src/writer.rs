use std::{
    collections::HashSet,
    fs::File,
    io::{Error, Write},
};

use rbx_dom_weak::{Instance, WeakDom, types::Ref};
use rbx_reflection::ReflectionDatabase;

pub struct Writer<'a> {
    file: &'a mut File,
    dom: &'a WeakDom,
    db: &'a ReflectionDatabase<'a>,
    indent: usize,
}

impl Writer<'_> {
    pub fn new<'a>(file: &'a mut File, dom: &'a WeakDom) -> Writer<'a> {
        Writer {
            file,
            dom,
            db: rbx_reflection_database::get().expect("failed to get reflection database"),
            indent: 0,
        }
    }

    pub fn write_instance(&mut self, instance: &Instance) -> Result<(), Error> {
        let class = self.db.classes.get(instance.class.into()).unwrap();
        let extends: HashSet<&str> = match &class.superclass {
            Some(superclass) => [superclass].into_iter().map(|cow| cow.as_ref()).collect(),
            None => ["Instance"].into(),
        };

        self.write_interface(&instance.class, extends, instance.children())?;
        Ok(())
    }

    fn write_interface(
        &mut self,
        name: &str,
        extends: HashSet<&str>,
        children: &[Ref],
    ) -> Result<(), Error> {
        self.write("interface ")?;
        self.write(name)?;
        self.write(" extends ")?;
        for extend in &extends {
            self.write(extend)?;
            if *extend != *extends.iter().last().unwrap() {
                self.write(", ")?;
            }
        }

        self.write(" ")?;
        self.write_interface_body(children)?;
        self.write_line("")
    }

    fn write_interface_body(&mut self, children: &[Ref]) -> Result<(), Error> {
        self.push_indent();
        self.write_line("{")?;
        self.write_properties(children)?;
        self.write("}")
    }

    fn write_properties(&mut self, children: &[Ref]) -> Result<(), Error> {
        let mut i = 0;
        let length = children.len();
        for &child_ref in children {
            let child = self.dom.get_by_ref(child_ref).unwrap();
            self.write("readonly ")?;
            self.write(&child.name)?;
            self.write(": ")?;
            self.write(&child.class)?;

            let descendants = child.children();
            if descendants.len() > 0 {
                self.write(" & ")?;
                self.write_interface_body(descendants)?;
            }

            i += 1;
            if i == length {
                self.pop_indent();
            }
            self.write_line(";")?;
        }
        Ok(())
    }

    fn push_indent(&mut self) -> () {
        self.indent += 1;
    }

    fn pop_indent(&mut self) -> () {
        self.indent -= 1;
    }

    fn write_line(&mut self, contents: &str) -> Result<(), Error> {
        self.write(contents)?;
        self.write("\n")?;
        self.write_indent()?;
        Ok(())
    }

    fn write_indent(&mut self) -> Result<(), Error> {
        Ok(for _ in 0..self.indent {
            self.write("  ")?;
        })
    }

    fn write(&mut self, contents: &str) -> Result<(), Error> {
        self.file.write(contents.as_bytes())?;
        Ok(())
    }
}
