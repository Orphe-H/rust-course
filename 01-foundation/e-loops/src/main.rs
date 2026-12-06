fn exercice1() {
    let mut compteur = 0;
    let double = loop {
        compteur += 1;
        if compteur == 5 {
            break compteur * 2;
        }
    };
    println!("{}", double);
}

fn exercice2() {
    let mut compte = 5;
    while compte > 0 {
        println!("{}", compte);
        compte -= 1;
    }
    println!("Décollage !");
}

fn main() {
    exercice1();

    exercice2();
}
