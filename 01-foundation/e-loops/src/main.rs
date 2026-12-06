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

fn exercice4() {
    let mut n = 0;
    let mut nb_affichage = 0;
    loop {
        n += 1;
        if n > 20 {
            break;
        }

        if n % 3 == 0 {
            continue;
        }

        println!("{}", n);
        nb_affichage += 1;
    }
    println!("{}", nb_affichage); // j'en trouve 14
}

fn exercice5() {
    'boucle_i: for i in 1..=5 {
        for j in 1..=5 {
            if i * j > 10 {
                println!("{} * {} = {}", i, j, i * j);
                break 'boucle_i;
            }
        }
    }
}

fn main() {
    exercice1();

    exercice2();

    exercice3();

    exercice4();

    exercice5();
}

// validation
// 1- La différence est que loop s'execute indéfiniment tant qu'une instruction break ne s'execute pas
// tandis while se répète jusqu'à ce que la condition soit remplie.  J'utilise while quand je connais la
// condition de sortie et loop quand je cherche à obtenir un résultat avant de quitter la boucle.
// 2- on utilise un for pour une collection car on connais les valeurs de cette collection.
// 3- continue saute une itération tandis que break quitte la boucle.
