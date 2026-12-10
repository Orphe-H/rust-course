use std::collections::{HashMap, HashSet};

fn main() {
    // part 1
    let mut notes = vec![10, 17, 9, 14];
    notes.push(7);
    notes.pop();
    let nb_notes = notes.len();
    println!("nombre de notes : {nb_notes}");

    let mut somme_notes = 0;
    for note in &notes {
        somme_notes += note;
    }
    let moy_notes: f32 = somme_notes as f32 / nb_notes as f32;
    println!("moyenne : {moy_notes}");

    // part 2
    println!("{}", notes[0]);
    println!("{:?}", notes.get(100)); // il donne None
    if notes.get(100).is_none() {
        println!("indice hors bornes")
    }

    // part 3
    let mots = vec!["chat", "chien", "chat", "oiseau", "chien", "chat"];
    let mut carte: HashMap<&str, u32> = HashMap::new();
    for mot in &mots {
        if carte.contains_key(mot) {
            let mot_option = carte.get(mot);
            carte.insert(mot, mot_option.copied().unwrap_or(0) + 1);
        } else {
            carte.insert(mot, 1);
        }
    }
    println!("{:?}", carte);

    for (mot, compte) in &carte {
        println!("{} {}", mot, compte);
    }

    // part 4
    let unique_mots: HashSet<_> = mots.iter().copied().collect();
    let mut unique_mots_tri: Vec<_> = unique_mots.into_iter().collect();
    unique_mots_tri.sort();
    println!("{:?}", unique_mots_tri);
}

// validation
// 1- notes[100] panic quand l'index n'existe pas tandis qu'avec notes.get(100) on reçoit un None quand l'index n'existe pas et Some(valeur) quand il existe.
// 2- parce que la collection sera modifiée après l'insert, insert emprunte le HashMap de façon mutable.
// 3- une clé ne peut existe en double valeur dans un HashMap elle sera écrasé si on l'insère de nouveau. Pour un HashSet la nouvelle insertion est ignorée.
