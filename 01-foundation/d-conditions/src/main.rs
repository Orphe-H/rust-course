fn categorie_temperature(temperature: i32) {
    if temperature < 0 {
        println!("gel");
    } else if temperature < 15 {
        println!("froid");
    } else if temperature < 25 {
        println!("doux");
    } else {
        println!("chaud");
    }
}

fn comparer_textes(texte1: &str, texte2: &str) {
    println!("Comparaison de {} et {}", texte1, texte2);
    println!("egalité : {}", texte1 == texte2);
    println!("différence : {}", texte1 != texte2);
    println!("{} inférieur à {} : {}", texte1, texte2, texte1 < texte2);
}

fn conditions_combinees() {
    let a = 5;
    let b = 10;
    println!("{}", a < b && b < 20);
    println!("{}", a > b || b > 5);
    println!("{}", !(a == b));

    println!("{}", (a < b) && (b < 20));
    println!("{}", (a > b) || (b > 5));
    println!("{}", !(a == b));

    println!("{}", a < b && b < 20);
    println!("{}", a > b || b > 5);
    println!("{}", !(a == b));
}

fn afficher_signe(n: i32) {
    let signe = if n < 0 {
        "-"
    } else if n == 0 {
        "0"
    } else {
        "+"
    };
    /* } else if n == 0 {
       |  ____________^
    40 | |         "0"
       | |         --- found here
    41 | |     };
       | |_____^ expected `&str`, found `()` */
    println!("{} est de signe {}", n, signe);
}

fn statut_age(age: u32) {
	let statut = if age >= 18 { "majeur" } else { "mineur" };
    println!("{}", statut);
    let statut = if age >= 18 { 
    	"majeur"
     /*  "majeur";
           | |         ---------
           | |         |       |
           | |         |       help: consider removing this semicolon
           | |         expected because of this
        58 | |     } else {
        59 | |         "mineur"
           | |         ^^^^^^^^ expected `()`, found `&str` 
    */
    /*
    57 | |         "majeur"
       | |         -------- expected because of this
    58 | |     } else {
    59 | |         0
       | |         ^ expected `&str`, found integer
    60 | |     };
       | |_____- `if` and `else` have incompatible types
    */
    } else { 
     	"mineur"
    };
    println!("{}", statut);
}

fn frais_montant(montant: u32) {
	let frais = if montant > 100 { montant * 5/ 100 } else { 0 };
    println!("frais : {}", frais);
}

fn main() {
    let reussite: bool = true;
    let note: u32 = 13;

    if reussite {
        println!("admis");
    } else {
        println!("ajourné");
    }

    /*
    if note {}
       if note {}
       |        ^^^^ expected `bool`, found `u32`
     */
    if note > 10 {
        println!("réussi");
    } else {
        println!("échoué");
    }

    categorie_temperature(-3);
    categorie_temperature(8);
    categorie_temperature(20);
    categorie_temperature(31);

    let chat: &str = "chat";
    let chien: &str = "chien";
    comparer_textes(chat, chien);

    let chien: &str = "chat";
    comparer_textes(chat, chien);

    conditions_combinees();

    afficher_signe(-5);
    afficher_signe(0);
    afficher_signe(7);

    let age: u32 = 22;
    statut_age(age);

    let montant: u32 = 7000;
    frais_montant(montant);
}
