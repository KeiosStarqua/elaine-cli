use std::fs;
use std::path::Path;

use crate::templates::render_project;

pub fn run_init(name: Option<String>, bare: bool) {
    if bare {
        let root = Path::new(".elaine");
        fs::create_dir_all(root).expect("Failed to create .elaine directory");
        println!("Initialized empty Elaine registry (.elaine/)");
        return;
    }

    let name = name.expect("Project name required unless --bare is used");
    init_project(&name);
}

pub fn init_project(name: &str) {
    let root = Path::new(name);

    if root.exists() {
        panic!("Directory '{}' already exists", name);
    }

    fs::create_dir_all(root.join("sections"))
        .expect("Failed to create sections directory");

    fs::create_dir_all(root.join("figures"))
        .expect("Failed to create figures directory");

    fs::create_dir_all(root.join(".elaine"))
        .expect("Failed to create .elaine directory");

    let files = render_project(name);

    for file in files {
        let path = root.join(file.path);

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .expect("Failed to create parent directory");
        }

        write_file(&path, &file.contents);
    }

    println!("Project '{}' initialized.", name);
}

fn write_file(path: &Path, contents: &str) {
    fs::write(path, contents).expect("Failed to write file");
}