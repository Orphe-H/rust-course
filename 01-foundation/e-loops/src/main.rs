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

fn main() {
    exercice1();
}
