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
    println!("égalité : {}", texte1 == texte2);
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

    println!("{}", true && true);
    println!("{}", false || false);
    println!("{}", !false);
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
    let frais = if montant > 100 { montant * 5 / 100 } else { 0 };
    println!("frais : {}", frais);
}

fn simple_match(n: i32) {
    match n {
        1 => println!("un"),
        2 => println!("deux"),
        3 => println!("match"),
        _ => println!("autre"),
        /*
        133 |     match n {
            |           ^ patterns `i32::MIN..=0_i32` and `3_i32..=i32::MAX` not covered
            |
            = note: the matched value is of type `i32`
        help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern, a match arm with multiple or-patterns as shown, or multiple match arms
            |
        135 ~         2 => println!("deux"),
        136 ~         i32::MIN..=0_i32 | 3_i32..=i32::MAX => todo!(),
            |

        For more information about this error, try `rustc --explain E0004`.
        error: could not compile `d-conditions` (bin "d-conditions") due to 1 previous error
         */
    }
}

fn resultat_note(note: i32) {
    match note {
        8 | 9 => println!("repêchage"),
        0..=9 => println!("échec"),
        10..=20 => println!("réussite"),
        _ => println!("note invalide"),
    }
}

fn categorie_temperature_match(temperature: i32) {
    match temperature {
        t if t < 0 => println!("gel"),
        t if t < 15 => println!("froid"),
        t if t < 25 => println!("doux"),
        _ => println!("chaud"),
    }
}

fn nom_jour(jour: i32) {
    let nom = match jour {
        1 => "lundi",
        2 => "mardi",
        /*
         _______________-
        130 | |         1 => "lundi",
            | |              ------- this is found to be of type `&str`
        131 | |         2 => 2,
            | |              ^ expected `&str`, found integer
        132 | |         3 => "mercredi",
        ...   |
        137 | |         _ => "jour invalide",
        138 | |     };
            | |_____- `match` arms have incompatible types
          */
        3 => "mercredi",
        4 => "jeudi",
        5 => "vendredi",
        6 => "samedi",
        7 => "dimanche",
        _ => "jour invalide",
    };
    println!("{}", nom);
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

    let n: i32 = 10;
    simple_match(n);

    resultat_note(8);

    categorie_temperature_match(-3);
    categorie_temperature_match(8);
    categorie_temperature_match(20);
    categorie_temperature_match(31);
    // on obtient les mêmes résultats

    let jour: i32 = 4;
    nom_jour(jour);
}

// validation
// 1- parce que if ne prend qu'un booléen et ne convertit pas de nombre ou autre en booléen.
// 2- pour un bloc if / else if / else un seul bloc s'execute, le premier dont la condition est vraie sinon le else.
// 3- il produit une valeur qu'on stocke dans une variable.
// 4- au lieu des ternaires on utilise if comme une expression. Pour cela on s'assure que la derniere ligne de chaque bloc ne se termine pas par un ; et que le type retourné par chaque bloc soit le même.
// // il faut forcément un else et un ; à la fin du bloc.
// 5- parce que le match doit être exhaustif et couvrir toutes les valeurs possibles. le motif _ représente un joker pour contenir toutes les valeurs qui ne sont pas couvertes par les autres bras.
// 6- Je préfère un match quand j'ai plus de 2 valeurs bien connus pour ma variable et je n'ai pas de condition complexe.
// 6- match convient mieux pour des valeurs précises, des plages, ou anum alors if / else if convient mieux aux conditions complexes.

