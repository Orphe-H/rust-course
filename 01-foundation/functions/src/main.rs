fn afficher_titre() {
    println!("=== Rust course - Bobby Orphé ===");
}

fn afficher_mesure(nom: &str, valeur: usize) {
    println!("mesure {} : {}", nom, valeur);
}

fn contient_tiret(texte: &str) -> bool {
    texte.contains('-')
}

fn est_blanc(texte: &str) -> bool {
    texte.trim().is_empty()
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

fn analyser(texte: &str) -> (bool, usize) {
    (contient_tiret(texte), texte.len())
}

fn main() {
    afficher_titre();
    afficher_mesure("celsius", "celsius".len());

    if contient_tiret("2024-05-12") {
        println!("Contient tiret.");
    } else {
        println!("Ne contient pas tiret.");
    }

    if est_blanc("") {
        println!("'' est blanc.");
    } else {
        println!("'' n'est pas blanc.");
    }

    if est_blanc("   ") {
        println!("'  ' est blanc.");
    } else {
        println!("'  ' n'est pas blanc.");
    }

    let nombre = 26;
    println!("Le double de {} est {}.", nombre, calcul_double(nombre));

    let mot = "Hello!";
    if mot_utile(mot) {
        println!("Mot utile.");
    } else {
        println!("Mot inutile.");
    }

    let (a_tiret, analyse_longueur) = analyser("2024-05-12");
    if a_tiret {
        println!("2024-05-12 contient '-' longueur : {}", analyse_longueur);
    } else {
        println!(
            "2024-05-12 ne contient pas '-' longueur : {}",
            analyse_longueur
        );
    }

    let resultat_analyse = analyser("Hello world!");
    println!(
        "resultat analyse : {} {}",
        resultat_analyse.0, resultat_analyse.1
    );
}

// Validation
// 1. Parce que Rust ne déduit pas les types des paramètres et ça permet de comprendre ce que fait la fonction en une lecture.
// 2. Une instruction ne produit pas de valeur tandis qu'une expression produit une valeur. Le ; est considéré comme une expression.
// 3. Pour cette fonction on utilise un &str car on ne veut pas modfier la valeur de la chaîne de caractères.
