fn exercice1() {
	let s1 = String::from("hello");
    let s2 = s1.clone(); // s1 est DÉPLACÉ dans s2

    println!("{}", s1); // ❌ s1 n'est plus propriétaire
    /* let s1 = String::from("hello");
      |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
    3 |     let s2 = s1; // s1 est DÉPLACÉ dans s2
      |              -- value moved here
    4 |
    5 |     println!("{}", s1); // ❌ s1 n'est plus propriétaire
      |                    ^^ value borrowed here after move
      |
    help: consider cloning the value if the performance cost is acceptable
      |
    3 |     let s2 = s1.clone();  */
    println!("{}", s2);   // ✅

    let a = 5;
    let b = a;

    println!("{}", a);
    println!("{}", b);
}

fn afficher(texte: &str) {
	println!("{} : {}", texte, texte.len());
}

fn ajouter_exclamation(texte: &mut String) {
	texte.push_str(" !");
}

fn main() {
	exercice1();

	let texte_a_afficher = String::from("bonjour tout le monde");
	afficher(&texte_a_afficher);
	println!("{}", texte_a_afficher);

	let mut chaine = String::from("bonsoir tout le monde");
	let ma_chaine = &mut chaine;
	ajouter_exclamation(ma_chaine);
	println!("{}", ma_chaine);
}
