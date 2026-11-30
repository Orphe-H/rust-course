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
}
