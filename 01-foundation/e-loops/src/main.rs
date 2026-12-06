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
    let mut compte: i32 = 5;
    while compte > 0 {
        println!("{}", compte);
        compte -= 1;
    }
    println!("Décollage !");
}

fn exercice3() {
    println!("Table de multiplication de 7");
    for i in 1..=10 {
        println!("7 * {} = {}", i, 7 * i);
    }

    let mut somme: i32 = 0;
    for i in 1..=100 {
        somme += i;
    }
    println!("Somme des entiers de 1 à 100 : {}", somme);

    let notes = [12, 9, 15, 7];
    for note in &notes {
        println!("{} / 20", note);
    }
}

fn main() {
    exercice1();

    exercice2();

    exercice3();
}
