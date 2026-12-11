use std::path::{Path, PathBuf};

fn verify(elem: &str) {
    let chemin = Path::new(elem);
    println!(
        "{elem} : exists={} dir={} file={}",
        chemin.exists(),
        chemin.is_dir(),
        chemin.is_file()
    );
}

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

    // part 3
    verify("src");
    verify("Cargo.toml");
    verify("ce_fichier_n_existe_pas.txt");

    // part 4
    // 2- j'obtiens ceci
    /*
    false
    false
    false
    false
    false
    false
    false
    false
    false
     */
    //3- un chemin relatif est obtenu depuis le dossier courant d'execution du binaire.

    // part 5
    let mut buf = PathBuf::new();
    buf.push("dossier");
    buf.push("fichier.txt");
    println!("{:?}", buf.display());
    println!("{:?}", buf.extension());
}

// valider
// 1- parce que le fomat des chemins change en fonction du système d'exploitation / sous linux ou MacOS et \ sur windows
// 2- il renvoi un Some parce qu'il n'y a pas forcément un fichier par exemple pour un chemin se terminant par /
// 3- il part du dossier d'execution de l'executable.
