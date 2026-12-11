use std::path::Path;

fn main() {
	// part 1
    let chemin_notes = Path::new("data").join("notes.txt");
    println!("{}", chemin_notes.display());
    let chemin_archive = Path::new("data").join("archive").join("notes.txt");
    // println!("{}", chemin_archive); // error[E0277]: `PathBuf` doesn't implement `std::fmt::Display`
    println!("{}", chemin_archive.display());
}
