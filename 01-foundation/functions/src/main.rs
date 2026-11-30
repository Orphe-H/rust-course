fn afficher_titre() {
    println!("=== Rust course - Bobby Orphé ===");
}

fn afficher_mesure(nom: &str, valeur: usize) {
    println!("mesure {} : {}", nom, valeur);
}

fn contient_tiret(texte: &str) -> bool {
    texte.contains("-")
}

fn est_blanc(texte: &str) -> bool {
    texte.is_empty()
}

fn calcul_double(nombre: i32) -> i32 {
    nombre * 2
    /*
       17 | fn erreur_double(nombre : i32) -> i32 {
    |    -------------                  ^^^ expected `i32`, found `()`
    |    |
    |    implicitly returns `()` as its body has no tail or `return` expression
         18 |     nombre * 2;
    |               - help: remove this semicolon to return this value

         For more information about this error, try `rustc --explain E0308`.
         error: could not compile `functions` (bin "functions") due to 1 previous error
      */
}

fn mot_utile(mot: &str) -> bool {
    if est_blanc(mot) {
        return false;
    }
    true
}

fn main() {
    afficher_titre();
    afficher_mesure("celsius", "celsius".len());

    if contient_tiret("2024-05-12") {
        println!("Contient tiret.");
    } else {
        println!("Ne contient pas tiret.");
    }

    if est_blanc("   ") {
        println!("Est vide.");
    } else {
        println!("N'est pas vide.");
    }

    let nombre = 26;
    println!("Le double de {} est {}.", nombre, calcul_double(26));

    let mot = "Hello!";
    if mot_utile(mot) {
        println!("Mot utile.");
    } else {
        println!("Mot inutile.");
    }
}
