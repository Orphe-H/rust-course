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
}
