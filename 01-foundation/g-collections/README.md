# Cours : Les collections : `Vec`, `HashMap`, `HashSet`

Le chapitre précédent a manipulé des valeurs une par une. Rust fournit trois **collections** stockées en mémoire dynamique : elles peuvent grandir et rétrécir à l'exécution.

| Collection      | Contenu                 | Ordre | Doublons     |
| :-------------- | :---------------------- | :---- | :----------- |
| `Vec<T>`        | une liste de valeurs    | oui   | oui          |
| `HashMap<K, V>` | des paires clé → valeur | non   | clés uniques |
| `HashSet<T>`    | des valeurs sans ordre  | non   | jamais       |

1. **`Vec<T>` : la liste**

```rust
fn main() {
    let mut notes = vec![12, 15, 9];   // macro vec![]

    let mut vides: Vec<i32> = Vec::new(); // ou construction vide (type obligatoire)
    vides.push(7);

    println!("{} éléments", notes.len());

    notes.push(18);              // ajoute en fin
    let derniere = notes.pop();  // retire et renvoie en fin
}
```

**Accéder aux éléments** : deux façons, avec deux comportements très différents.

```rust
let notes = vec![12, 15, 9];

let premier = notes[0];        // index : plante (panic) si l'index n'existe pas
let essai = notes.get(99);     // renvoie un Option : None si inexistant
```

`notes[0]` est permis mais **risqué** : un indice hors bornes fait panic. `get()` ne plante jamais — il te dit simplement « rien ici ». Ce `Option`, tu le détailleras dans le chapitre 03-error-handling ; pour l'instant, retiens que `get` est la forme sûre.

**Parcourir** :

```rust
for note in &notes {
    println!("{}", note);
}
```

2. **`HashMap<K, V>` : clé → valeur**

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("rouge", 10);
    scores.insert("bleu", 20);

    let score = scores.get("rouge"); // Option<&i32>
    println!("{:?}", score);

    if scores.contains_key("vert") {
        println!("déjà présent");
    }
}
```

Trois points importants :

- la variable doit être `mut` pour pouvoir insérer ;
- **une clé ne peut exister qu'une fois** : réinsérer une clé écrase la valeur précédente ;
- les clés doivent implémenter `Hash` (`String`, `&str`, `int`… passent bien).

3. **`HashSet<T>` : uniques**

```rust
use std::collections::HashSet;

fn main() {
    let mut vues = HashSet::new();

    vues.insert("a");
    vues.insert("a"); // ignoré : déjà présent

    println!("{}", vues.len()); // 1
}
```

On l'utilise surtout pour **dédoublonner** :

```rust
let notes = vec![12, 15, 12, 9];
let uniques: HashSet<_> = notes.iter().copied().collect();
```

Le `_` laisse Rust déduire le type. On peut repasser en `Vec` : `let mut liste: Vec<_> = uniques.into_iter().collect();` puis `liste.sort();`.

4. **Ownership dans les collections**

Quand tu fais `v.push(chaine)`, le `String` est **déplacé** dans le `Vec` : il n'est plus utilisable dehors (voir la leçon ownership). Pour garder la valeur d'origine, il faut cloner :

```rust
let nom = String::from("alice");
liste.push(nom.clone()); // on garde nom utilisable
```

De même, `for x in &v` **emprunte** la collection : idéal pour lire sans la consommer.

**À retenir**

- `Vec` : liste indexée, `push`/`pop`, parcours avec `&v`.
- `v[i]` panique si l'indice est invalide ; `v.get(i)` renvoie un `Option` (sûr).
- `HashMap` : `insert`, `get`, `contains_key` ; clés uniques, la variable est `mut`.
- `HashSet` : valeurs uniques, parfait pour dédoublonner.
- Les collections **prennent possession** de ce qu'on y met : `clone()` si tu veux garder l'original.

**À consulter**

- The **Rust Programming Language**, chapitre 8 : **Common Collections** — 8.1 _Vectors_, 8.3 _Hash Maps_.
- Doc standard : [`std::collections::HashSet`](https://doc.rust-lang.org/std/collections/struct.HashSet.html) (le Book ne le couvre pas).

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

# Exercice

## Partie 1 : un `Vec`

1. Crée un `Vec` de 4 notes entières avec `vec![...]`.
2. Ajoute une 5ème note avec `push`, retire la dernière avec `pop`, puis affiche le nombre d'éléments.
3. Calcule et affiche la moyenne (somme÷ nombre). Attention : la somme se fait avec une boucle ou un itérateur, pas avec un index — mais tu peux essayer `notes[0] + notes[1] + …` pour comprendre pourquoi ce n'est pas tenable.

## Partie 2 : index sûr

1. Affiche `notes[0]`.
2. Affiche `notes.get(100)` avec `{:?}` : lis ce que le compilateur te donne (un indice sur le fameux `Option`…).
3. Écris un `if` sur `notes.get(100).is_none()` qui affiche `"indice hors bornes"` — tu viens de traiter proprement un cas d'erreur.

## Partie 3 : compter les occurrences

1. Déclare `let mots = vec!["chat", "chien", "chat", "oiseau", "chien", "chat"];`
2. Avec un `HashMap<String, u32>` (ou `HashMap<&str, u32>`), compte combien de fois chaque mot apparaît : pour chaque mot, teste avec `contains_key` puis `insert`, ou incrémente la valeur lue avec `get`.
3. Affiche chaque mot et son compte en parcourant la carte avec `for (mot, compte) in &carte`.

## Partie 4 : dédoublonner avec `HashSet`

À partir du même `Vec`, construis un `HashSet`, repars-en vers un `Vec`, trie-le avec `sort()` et affiche la liste des mots uniques dans l'ordre alphabétique.

**Pour valider**, réponds dans tes propres mots :

- Quelle est la différence de comportement entre `notes[100]` et `notes.get(100)` ?
- Pourquoi une variable `HashMap` a-t-elle besoin de `mut` pour un simple `insert` ?
- Que se passe-t-il si tu réinsères une clé déjà présente dans un `HashMap` ? Et dans un `HashSet` ?
