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
}
