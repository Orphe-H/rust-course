# Cours : Ownership, borrowing et références

C'est le concept le plus important de Rust : il explique pourquoi tu n'as **pas besoin de garbage collector**, et pourquoi le compilateur te bloque parfois sur une ligne qui te semble innocente.

1. **L'ownership : une seule propriétaire**

Chaque valeur en Rust a **une seule variable propriétaire**. Quand cette variable disparaît (fin du bloc), la valeur est **libérée automatiquement**.

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 est DÉPLACÉ dans s2

    // println!("{}", s1); // ❌ s1 n'est plus propriétaire
    println!("{}", s2);   // ✅
}
```

Ce mécanisme s'appelle un **move** (déplacement) : `s2` prend la place de `s1`, qui n'est plus utilisable. Rust refuse de libérer la même mémoire deux fois — d'où cette règle.

**Les types `Copy`**

Certains types sont si simples qu'ils sont **copiés** au lieu d'être déplacés : les entiers, les `bool`, les `char`, et les tuples de ces types.

```rust
let a = 5;
let b = a;      // copié
println!("{}", a); // ✅ a est toujours utilisable
```

La règle : `String` se déplace, `&str` et `i32` se copient.

2. **Les références : emprunter sans prendre possession**

Si l'on veut *utiliser* une valeur sans la prendre, on passe une **référence** (`&`), qu'on appelle un **emprunt** (*borrowing*) :

```rust
fn longueur(texte: &String) -> usize {
    texte.len()
} // texte n'est pas libéré : on ne faisait que le regarder

fn main() {
    let s1 = String::from("hello");
    let n = longueur(&s1);   // on emprunte s1

    println!("{} → {}", s1, n); // ✅ s1 est toujours valide
}
```

`&s1` crée un emprunt : la fonction **ne possède pas** la valeur, elle ne peut donc pas la détruire. À la fin, la propriétaire reste `s1`.

Plusieurs emprunts **immuables** coexistent sans problème :

```rust
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{} {}", r1, r2); // ✅ tout le monde ne fait que lire
```

3. **Les emprunts mutables : un seul à la fois**

Pour modifier la valeur via une référence, on écrit `&mut`. Mais Rust impose une règle stricte :

> **Soit un seul emprunt mutable, soit plusieurs emprunts immuables — jamais les deux en même temps.**

```rust
let mut s = String::from("hello");

let r1 = &mut s;
let r2 = &mut s; // ❌ deuxième emprunt mutable simultané
```

Et ceci non plus :

```rust
let r1 = &s;      // lecture…
let r2 = &mut s;  // ❌ modification pendant la lecture
println!("{} {}", r1, r2);
```

Cette règle **élimine les data races à la compilation**, avant même de lancer le programme. Les erreurs sont longues à lire mais elles disent précisément quoi faire : attendre que la première référence soit utilisée pour la dernière fois.

4. **Le slice : emprunter une partie d'une valeur**

Un **slice** est une vue sur une partie d'une collection, sans la posséder.

```rust
fn main() {
    let texte = String::from("bonjour le monde");

    let extrait = &texte[0..5]; // &str : « bonjo »
    println!("{}", extrait);
}
```

`&str` est le slice d'une `String` (ou d'un littéral) : c'est exactement ce que tu utilises déjà en paramètre pour « juste lire du texte ». Les tranches `[a..b]` vont de `a` inclus à `b` exclus ; `&texte[..5]` et `&texte[3..]` fonctionnent aussi.

**À retenir**

- Une valeur a **une seule propriétaire** ; quand elle sort du scope, elle est libérée.
- `String` est déplacé (move) ; les types `Copy` (entiers, `bool`, `char`) sont copiés.
- `&T` = emprunt **immuable** (plusieurs possibles), `&mut T` = emprunt **mutable** (un seul).
- Jamais d'emprunt mutable et d'emprunt immuable en même temps.
- Un slice (`&texte[a..b]`, `&str`) est une **vue** : il ne possède rien.

**À consulter**

- The **Rust Programming Language**, chapitre 4 : **Understanding Ownership**
  - 4.1 *What is Ownership?*
  - 4.2 *References and Borrowing*
  - 4.3 *The Slice Type*

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

# Exercice

Travaille dans un crate vierge (`cargo new ownership`). À chaque erreur, lis le message **en entier** : c'est le compilateur qui t'enseigne la règle.

## Partie 1 : observer un déplacement

1. Écris le code du cours avec `s1` et `s2`, décommente le `println!("{}", s1)`, lance `cargo build` et lis l'erreur (`borrow of moved value`).
2. Corrige de deux façons différentes : en supprimant l'affichage de `s1`, puis en utilisant `let s2 = s1.clone();`.
3. Refais le même test avec un `let a = 5; let b = a;` : constate qu'un entier, lui, se copie.

## Partie 2 : emprunter sans prendre

Écris une fonction `afficher(texte: &str)` qui affiche un message et sa longueur (`.len()`). Appelle-la depuis `main` avec un `String`, puis utilise encore ce `String` après l'appel : il doit toujours être valide.

## Partie 3 : emprunter mutable

Écris une fonction `ajouter_exclamation(texte: &mut String)` qui ajoute `" !"` à la fin avec `push_str`. Appelle-la avec `&mut ma_chaine`, puis affiche la chaîne modifiée.

## Partie 4 : provoquer les erreurs d'emprunt

Reprends la partie 3 et provoque volontairement ces deux erreurs, lis-les, puis corrige :

1. appeler `ajouter_exclamation` **deux fois en même temps** (crée deux `&mut` qui vivent simultanément — arrange-toi pour que les deux références soient utilisées après) ;
2. passer `&s` (immuable) à une fonction qui attend `&mut String`.

## Partie 5 : les slices

1. Avec `let texte = String::from("Rust est super");`, extrais `"super"` avec un slice `&texte[a..b]` (calcule les indices, ou trouve-les à l'œil : les indices sont en octets).
2. Écris une fonction `premiers_caracteres(texte: &str, n: usize) -> &str` qui retourne les `n` premiers caractères avec `&texte[..n]`. Appelle-la avec un littéral `"bonjour"` et avec un `String` : les deux fonctionnent grâce au *deref coercion* — c'est toute la puissance de prendre `&str`.

**Pour valider**, réponds dans tes propres mots :

- Que se passe-t-il concrètement quand tu écris `let s2 = s1;` avec un `String` ? Pourquoi `println!("{}", s1)` ne compile plus ?
- Combien d'emprunts mutables simultanés sont autorisés ? Et combien d'emprunts immuables ?
- Pourquoi ta fonction d'affichage prend-elle `&str` plutôt que `String` ? Que gagne-t-on ?
