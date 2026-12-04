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
}
