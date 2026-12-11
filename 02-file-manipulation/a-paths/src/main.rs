use std::path::Path;

fn main() {
	// part 1
    let chemin_notes = Path::new("data").join("notes.txt");
    println!("{}", chemin_notes.display());
    let chemin_archive = Path::new("data").join("archive").join("notes.txt");
    // println!("{}", chemin_archive); // error[E0277]: `PathBuf` doesn't implement `std::fmt::Display`
    println!("{}", chemin_archive.display());

    // part 2
    let rapport = Path::new("docs/rapport.final.pdf");
    println!("{:?}", rapport.file_name());
    println!("{:?}", rapport.file_stem());
    println!("{:?}", rapport.extension());
    println!("{:?}", rapport.parent());

    let docs = Path::new("docs");
    println!("{:?}", docs.file_name());
    println!("{:?}", docs.file_stem());
    println!("{:?}", docs.extension());
    println!("{:?}", docs.parent());
}
