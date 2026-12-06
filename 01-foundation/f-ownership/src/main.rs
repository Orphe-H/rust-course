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

fn exercice4() {
	let mut voiture = String::from("Nissan");
	let new_voiture = &mut voiture;
	// let new_voiture_2 = &mut voiture;
	ajouter_exclamation(new_voiture);
	/*  error[E0499]: cannot borrow `voiture` as mutable more than once at a time */
	// ajouter_exclamation(new_voiture_2);
	println!("{}", new_voiture);
	// println!("{}", new_voiture_2);

	// let s = String::from("Mercedes");
	// ajouter_exclamation(&s);
	/* error[E0308]: mismatched types
  --> src/main.rs:45:22
   |
	45 |     ajouter_exclamation(&s);
   |     ------------------- ^^ types differ in mutability
   |     |
   |     arguments to this function are incorrect
   |
   = note: expected mutable reference `&mut String`
                      found reference `&String`
	note: function defined here
  --> src/main.rs:30:4
   |
	30 | fn ajouter_exclamation(texte: &mut String) {
   |    ^^^^^^^^^^^^^^^^^^^ ------------------ */
}

fn premiers_caracteres(texte: &str, n: usize) -> &str {
	&texte[..n]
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

	exercice4();

 	let texte = String::from("Rust est super");
	let extrait = &texte[9..];
	println!("{}", extrait);

	let debut_bonjour = premiers_caracteres("bonjour", 4);
	println!("{}", debut_bonjour);

	let bonsoir: String = String::from("bonsoir");
	let debut_bonsoir = premiers_caracteres(&bonsoir, 4);
	println!("{}", debut_bonsoir);
}

// valider
// 1- la propriété de la chaîne est déplacée vers s2. ça ne compile parce que s1 n'est plus propriétaire de la valeur et est invalidée.
// 2- 1 seul emprunt mutable simultané est autorisé. Plusieurs emprunts immuables sont autorisés.
// 3- Prendre &str plutôt que String évite de prendre la propriété 
