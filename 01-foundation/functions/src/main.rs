fn afficher_titre() {
    println!("=== Rust course - Bobby Orphé ===");
}

fn afficher_mesure(nom: &str, valeur: usize) {
	println!("mesure {} : {}", nom, valeur);
}

fn main() {
	afficher_titre();
	afficher_mesure("celsius", "celsius".len());
}
